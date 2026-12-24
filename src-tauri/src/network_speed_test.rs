use std::time::{Duration, Instant};

use reqwest::{RequestBuilder, StatusCode};
use serde::Serialize;

use crate::ui_language::UiLanguage;

/// Result of a test, for the UI as `{ "state": "measured", "mbps": 180.4 }` or `{ "state": "unsupported" }`.
#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum NetworkSpeed
{
    Measured
    {
        mbps: f64,
    },
    /// The companion on the PC is from before the test and needs an update.
    Unsupported,
}

/// Measures the network from the PC to this device by downloading the companion's test data for about a second.
pub struct NetworkSpeedTest;

impl NetworkSpeedTest
{
    /// TCP speeds up during the first moments; what arrives then does not count.
    const WARM_UP: Duration = Duration::from_millis(300);

    /// How long the speed is measured after the warm-up.
    const MEASURING_TIME: Duration = Duration::from_millis(1000);

    /// Everything together, connecting included. The stream start waits for the test.
    const TIME_LIMIT: Duration = Duration::from_millis(2500);

    pub async fn run(request: RequestBuilder) -> Result<NetworkSpeed, String>
    {
        let mut response = request
            .timeout(Self::TIME_LIMIT)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if response.status() == StatusCode::NOT_FOUND
        {
            return Ok(NetworkSpeed::Unsupported);
        }
        if !response.status().is_success()
        {
            return Err(format!("{} {}", UiLanguage::pick("PC-Helfer antwortet mit", "PC companion answered with"), response.status()));
        }

        let start_time = Instant::now();
        let mut received_bytes: u64 = 0;
        // Time and bytes at the end of the warm-up, where measuring starts.
        let mut warm_up_end: Option<(Duration, u64)> = None;
        loop
        {
            match response.chunk().await
            {
                Ok(Some(chunk)) => received_bytes += chunk.len() as u64,
                // All data arrived early, a very fast network.
                Ok(None) => break,
                // A slow network ran into the time limit: what arrived until now still tells its speed.
                Err(error) if error.is_timeout() => break,
                Err(error) => return Err(error.to_string()),
            }
            let elapsed = start_time.elapsed();
            match warm_up_end
            {
                None if elapsed >= Self::WARM_UP => warm_up_end = Some((elapsed, received_bytes)),
                Some((measuring_start, _)) if elapsed >= measuring_start + Self::MEASURING_TIME => break,
                _ =>
                {}
            }
        }
        Self::speed(start_time.elapsed(), received_bytes, warm_up_end)
            .map(|mbps| NetworkSpeed::Measured { mbps })
            .ok_or_else(|| UiLanguage::pick("Netztest ohne Daten", "Speed test without data"))
    }

    /// Mbit/s after the warm-up; over the whole download when too little time or nothing came after it.
    /// None when nothing arrived at all.
    fn speed(elapsed: Duration, received_bytes: u64, warm_up_end: Option<(Duration, u64)>) -> Option<f64>
    {
        const SHORTEST_MEASURING_TIME: Duration = Duration::from_millis(200);
        if received_bytes == 0
        {
            return None;
        }
        let (measured_time, measured_bytes) = match warm_up_end
        {
            Some((measuring_start, warm_up_bytes)) if elapsed - measuring_start >= SHORTEST_MEASURING_TIME && received_bytes > warm_up_bytes =>
            {
                (elapsed - measuring_start, received_bytes - warm_up_bytes)
            }
            _ => (elapsed, received_bytes),
        };
        let seconds = measured_time.as_secs_f64().max(0.001);
        Some(measured_bytes as f64 * 8.0 / 1_000_000.0 / seconds)
    }
}

#[cfg(test)]
mod tests
{
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    /// A server for one request: sends `head`, then `block` every `pause` until the client hangs up.
    fn run_against(head: &'static str, block: Vec<u8>, pause: Duration) -> (Result<NetworkSpeed, String>, Duration)
    {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/api/speed-test", listener.local_addr().unwrap());
        thread::spawn(move ||
        {
            let (mut connection, _) = listener.accept().unwrap();
            let _ = connection.read(&mut [0u8; 4096]);
            let _ = connection.write_all(head.as_bytes());
            while connection.write_all(&block).is_ok()
            {
                thread::sleep(pause);
            }
        });
        let start_time = Instant::now();
        let request = reqwest::Client::new().get(url);
        let result = tauri::async_runtime::block_on(NetworkSpeedTest::run(request));
        (result, start_time.elapsed())
    }

    const ENDLESS_ANSWER: &str = "HTTP/1.1 200 OK\r\nContent-Length: 1000000000\r\n\r\n";

    #[test]
    fn warm_up_does_not_count()
    {
        // 1 MB in the first 300 ms, then 25 MB in one second = 200 Mbit/s.
        let mbps = NetworkSpeedTest::speed(Duration::from_millis(1300), 26_000_000, Some((Duration::from_millis(300), 1_000_000)));
        assert_eq!(mbps.map(f64::round), Some(200.0));
    }

    #[test]
    fn short_or_empty_downloads()
    {
        // Everything arrived within 100 ms.
        let mbps = NetworkSpeedTest::speed(Duration::from_millis(100), 12_500_000, None);
        assert_eq!(mbps.map(f64::round), Some(1000.0));
        assert_eq!(NetworkSpeedTest::speed(Duration::from_millis(2500), 0, None), None);
    }

    #[test]
    fn measures_a_steady_network()
    {
        // 50 kB every 10 ms: at most 40 Mbit/s, a bit less because of the sleeps.
        let (result, duration) = run_against(ENDLESS_ANSWER, vec![7; 50_000], Duration::from_millis(10));
        let Ok(NetworkSpeed::Measured { mbps }) = result else
        {
            panic!("{:?}", result);
        };
        assert!(mbps > 15.0 && mbps < 45.0, "{}", mbps);
        assert!(duration < Duration::from_secs(2), "{:?}", duration);
    }

    #[test]
    fn old_companion_is_unsupported()
    {
        let (result, _) = run_against("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n", Vec::new(), Duration::from_secs(1));
        assert_eq!(result, Ok(NetworkSpeed::Unsupported));
    }

    #[test]
    fn a_silent_pc_ends_at_the_time_limit()
    {
        let (result, duration) = run_against("", Vec::new(), Duration::from_secs(1));
        assert!(result.is_err());
        assert!(duration < NetworkSpeedTest::TIME_LIMIT + Duration::from_millis(500), "{:?}", duration);
    }

    /// Against a real companion: `ALBEDO_COMPANION_PORT=47996 ALBEDO_TEST_HOST=192.168.178.36 cargo test real_companion -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn measures_a_real_companion()
    {
        let host = std::env::var("ALBEDO_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".into());
        let request = crate::companion_client::CompanionClient::for_host(&host).unwrap().speed_test_request();
        let start_time = Instant::now();
        let result = tauri::async_runtime::block_on(NetworkSpeedTest::run(request));
        println!("{:?} after {:?}", result, start_time.elapsed());
        assert!(matches!(result, Ok(NetworkSpeed::Measured { .. })));
    }

    #[test]
    fn a_crawling_network_still_gives_a_speed()
    {
        // 1 kB every 700 ms, far below 1 Mbit/s: the time limit ends it.
        let (result, duration) = run_against(ENDLESS_ANSWER, vec![7; 1000], Duration::from_millis(700));
        let Ok(NetworkSpeed::Measured { mbps }) = result else
        {
            panic!("{:?}", result);
        };
        assert!(mbps < 1.0, "{}", mbps);
        assert!(duration < NetworkSpeedTest::TIME_LIMIT + Duration::from_millis(500), "{:?}", duration);
    }
}
