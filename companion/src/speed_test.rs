use std::fs::File;
use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

use tiny_http::{Header, Request, Response, StatusCode};

/// `GET /api/speed-test`: random bytes the Deck downloads to measure the network to this PC.
/// Each test runs on its own thread, because the API answers one request after another and must not
/// wait for a test (above all not `POST /api/stream-display` right before a stream).
pub struct SpeedTest
{
    running_tests: Arc<AtomicUsize>,
}

/// One running test; gives its place back when the thread ends, however it ends.
struct RunningTest
{
    running_tests: Arc<AtomicUsize>,
}

impl Drop for RunningTest
{
    fn drop(&mut self)
    {
        self.running_tests.fetch_sub(1, Ordering::SeqCst);
    }
}

impl SpeedTest
{
    pub const PATH: &'static str = "/api/speed-test";

    /// About one second at 1 Gbit/s. The Deck hangs up as soon as it has measured long enough.
    const TEST_BYTES: usize = 128 * 1024 * 1024;

    /// More than one, so a test whose client vanished (it ends with the TCP timeout) blocks nobody.
    const MAXIMUM_RUNNING_TESTS: usize = 3;

    pub fn new() -> SpeedTest
    {
        SpeedTest { running_tests: Arc::new(AtomicUsize::new(0)) }
    }

    /// Answers the request in the background; gives it back when too many tests are running.
    pub fn start(&self, request: Request) -> Result<(), Request>
    {
        let previously_running = self.running_tests.fetch_add(1, Ordering::SeqCst);
        let running_test = RunningTest { running_tests: self.running_tests.clone() };
        if previously_running >= Self::MAXIMUM_RUNNING_TESTS
        {
            return Err(request);
        }
        thread::spawn(move ||
        {
            let _running_test = running_test;
            if let Err(error) = Self::send_test_data(request)
            {
                eprintln!("Netztest: {}", error);
            }
        });
        Ok(())
    }

    fn send_test_data(request: Request) -> std::io::Result<()>
    {
        // Random, so nothing on the way (VPN, proxy) can compress it.
        let test_data = File::open("/dev/urandom")?.take(Self::TEST_BYTES as u64);
        let content_type_header = Header::from_bytes("Content-Type", "application/octet-stream").expect("static header");
        let response = Response::new(StatusCode(200), vec![content_type_header], test_data, Some(Self::TEST_BYTES), None)
            .with_chunked_threshold(usize::MAX);
        // The Deck hanging up early is the normal end, tiny_http reports it as Ok.
        request.respond(response)
    }
}

#[cfg(test)]
mod tests
{
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::time::Duration;

    use tiny_http::Server;

    use super::*;

    fn open_test(address: &str) -> TcpStream
    {
        let mut connection = TcpStream::connect(address).unwrap();
        connection.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        write!(connection, "GET {} HTTP/1.1\r\nHost: test\r\n\r\n", SpeedTest::PATH).unwrap();
        connection
    }

    #[test]
    fn tests_run_in_the_background_and_are_limited()
    {
        let server = Server::http("127.0.0.1:0").unwrap();
        let address = server.server_addr().to_string();
        let speed_test = SpeedTest::new();

        // None of these clients reads, so every test hangs in its thread while `start` returns.
        let mut connections = Vec::new();
        for _ in 0..SpeedTest::MAXIMUM_RUNNING_TESTS
        {
            connections.push(open_test(&address));
            assert!(speed_test.start(server.recv().unwrap()).is_ok());
        }
        connections.push(open_test(&address));
        assert!(speed_test.start(server.recv().unwrap()).is_err());
        assert_eq!(speed_test.running_tests.load(Ordering::SeqCst), SpeedTest::MAXIMUM_RUNNING_TESTS);

        let mut first_bytes = [0u8; 4096];
        connections[0].read_exact(&mut first_bytes).unwrap();
        let answer_start = String::from_utf8_lossy(&first_bytes).to_string();
        assert!(answer_start.starts_with("HTTP/1.1 200"));
        assert!(answer_start.contains(&format!("Content-Length: {}", SpeedTest::TEST_BYTES)));

        // Hanging up ends the tests and frees their places.
        drop(connections);
        for _ in 0..50
        {
            if speed_test.running_tests.load(Ordering::SeqCst) == 0
            {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        panic!("speed tests keep running after the clients hung up");
    }
}
