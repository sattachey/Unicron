use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use unicron_protocol::Device;

fn main() {
    let listener = match TcpListener::bind("127.0.0.1:7878") {
        Ok(l) => {
            println!("Coordinator listening");
            l
        }
        Err(e) => {
            println!("Error: {}", e);
            return;
        }
    };

    match listener.accept() {
        Ok((mut stream, address)) => {
            println!("Daemon connected from {}", address);

            let mut reader = BufReader::new(stream);
            let mut message = String::new();

            reader
                .read_line(&mut message)
                .expect("Failed to read message");

            let device: Device = serde_json::from_str(&message)
                .expect("Failed to deserialise device");

            println!(
                "Registered device: {}\nOperating system: {}\nAddress: {}\nStatus: {}",
                device.name, device.os, device.address, device.status
            )
        }

        Err(e) => {
            println!("Error: {}", e);
        }
    }
}
