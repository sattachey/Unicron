use unicron_protocol::Device;
use std::env::consts::OS;
use std::process::{Command, exit};
use std::net::TcpStream;
use std::io::Write;

fn get_hostname() -> String {

    let hostname = Command::new("hostname")
        .output()
        .expect("Failed to retrieve hostname");

    let hostname = String::from_utf8(hostname.stdout)
        .expect("Invalid UTF-8")
        .trim()
        .to_string();

    hostname

}

fn connect_coordinator() -> TcpStream {
    match TcpStream::connect("127.0.0.1:7878") {

        Ok(o) => {
            println!("Connecion established");
            o
        }

        Err(e) => {
            println!("Connection failed: {}", e);
            exit(1);
        }

    }
}

fn main() {

    let device = Device {
        name: get_hostname(),
        os: String::from(OS),
        address: String::from("127.0.0.1"),
        status: true,
    };

    let json = serde_json::to_string(&device)
        .expect("Failed to serialise device");

    println!("{}", json);

    let mut stream = connect_coordinator();

    writeln!(stream, "{}", json)
        .expect("Failed to send device information");

    println!("Device Information: {} {} {} {}", device.name, device.os, device.address, device.status)

}
