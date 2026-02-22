use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::Duration;

const LOCAL: &str = "127.0.0.1:6000";
const MSG_SIZE: usize = 32;

fn main() {
    let mut client = match connect_with_retry(LOCAL, 20, Duration::from_millis(250)) {
        Ok(stream) => stream,
        Err(err) => {
            eprintln!("Could not connect to server at {}: {}", LOCAL, err);
            eprintln!("Start the server first, then run the client again.");
            return;
        }
    };

    let mut reader = client
        .try_clone()
        .expect("Failed to clone socket for read thread");

    client
        .set_nonblocking(true)
        .expect("Failed to initialize non-blocking");

    reader
        .set_nonblocking(true)
        .expect("Failed to initialize non-blocking reader");

    thread::spawn(move || loop {
        let mut buff = vec![0; MSG_SIZE];
        match reader.read_exact(&mut buff) {
            Ok(_) => {
                let msg = buff.into_iter().take_while(|&x| x != 0).collect::<Vec<_>>();
                let msg = String::from_utf8(msg).expect("Failed to convert message to string");
                println!("Received message: {}", msg);
            }
            Err(ref err) if err.kind() == ErrorKind::WouldBlock => (),
            Err(_) => {
                println!("Failed to receive message");
                break;
            }
        }
        thread::sleep(Duration::from_millis(100));
    });

    println!("Connected to server at {}", LOCAL);
    println!("Type messages to send to the server. Type 'exit' to quit.");
    loop {
        let mut buff = String::new();
        io::stdin()
            .read_line(&mut buff)
            .expect("Failed to read from stdin");
        let msg = buff.trim().to_string();
        if msg == "exit" {
            break;
        }

        let mut out = msg.into_bytes();
        out.resize(MSG_SIZE, 0);
        if let Err(err) = client.write_all(&out) {
            eprintln!("Failed to send message to server: {}", err);
            break;
        }
    }
    println!("Bye Bye! \n Exiting...");
}

fn connect_with_retry(addr: &str, attempts: usize, delay: Duration) -> std::io::Result<TcpStream> {
    let mut last_err = None;
    for _ in 0..attempts {
        match TcpStream::connect(addr) {
            Ok(stream) => return Ok(stream),
            Err(err) => {
                last_err = Some(err);
                thread::sleep(delay);
            }
        }
    }

    Err(last_err
        .unwrap_or_else(|| std::io::Error::new(ErrorKind::ConnectionRefused, "connection failed")))
}
