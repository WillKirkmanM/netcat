use std::env;
use std::io::{self};
use std::net::{TcpListener, TcpStream};
use std::process;
use std::thread;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage:");
        eprintln!("  Listen mode:  {} -l <port>", args[0]);
        eprintln!("  Connect mode: {} <host> <port>", args[0]);
        process::exit(1);
    }

    if args[1] == "-l" {
        // Listen Mode (Server)
        let port = &args[2];
        let address = format!("0.0.0.0:{port}");
        
        let listener = TcpListener::bind(&address).unwrap_or_else(|e| {
            eprintln!("Failed to bind to {address}: {e}");
            process::exit(1);
        });
        
        println!("Listening on {address}...");

        match listener.accept() {
            Ok((stream, addr)) => {
                println!("Connection accepted from {addr}");
                handle_connection(stream);
            }
            Err(e) => eprintln!("Failed to accept connection: {e}"),
        }
    } else {
        // Connect Mode (Client)
        let host = &args[1];
        let port = &args[2];
        let address = format!("{host}:{port}");

        match TcpStream::connect(&address) {
            Ok(stream) => {
                println!("Connected to {address}");
                handle_connection(stream);
            }
            Err(e) => {
                eprintln!("Failed to connect to {address}: {e}");
                process::exit(1);
            }
        }
    }
}

/// Handles the bidirectional I/O for an established connection.
fn handle_connection(stream: TcpStream) {
    // Clone the stream so we can read and write simultaneously across threads.
    // try_clone() creates a new independent handle to the same underlying socket.
    let mut stream_clone = stream.try_clone().expect("Failed to clone TCP stream");

    // Spawn a thread to read from the network and write to stdout
    let read_thread = thread::spawn(move || {
        let mut stdout = io::stdout();
        let mut network_reader = stream;
        // Copies data from the TCP stream to the console
        let _ = io::copy(&mut network_reader, &mut stdout);
    });

    // The main thread will read from stdin and write to the network
    let mut stdin = io::stdin();
    // Copies data from the console to the TCP stream
    let _ = io::copy(&mut stdin, &mut stream_clone);

    // Wait for the read thread to finish before exiting
    let _ = read_thread.join();
}