use phimatrix::villa::web;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream},
    time::{Duration, Instant},
};
fn handle(mut stream: TcpStream, catalog: Option<&[phimatrix::villa::catalog::Star]>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut header = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !header.windows(4).any(|w| w == b"\r\n\r\n") {
        let mut chunk = [0; 1024];
        let n = stream.read(&mut chunk)?;
        if n == 0 || header.len() + n > 8192 || Instant::now() > deadline {
            return Ok(());
        }
        header.extend_from_slice(&chunk[..n]);
    }
    let Ok(text) = std::str::from_utf8(&header) else {
        return Ok(());
    };
    let Some(first) = text.lines().next() else {
        return Ok(());
    };
    let parts: Vec<_> = first.split_whitespace().collect();
    if parts.len() != 3 || parts[2] != "HTTP/1.1" {
        return Ok(());
    }
    let response = web::response_with_catalog(parts[0], parts[1], catalog);
    stream.write_all(response.headers().as_bytes())?;
    if parts[0] != "HEAD" {
        stream.write_all(&response.body)?;
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 2 {
        return Err("usage: villa_web [PORT] [LOCAL_CATALOG_TSV] (loopback only)".into());
    }
    let catalog = args.get(1).map(|path| -> Result<_, Box<dyn std::error::Error>> { Ok(phimatrix::villa::catalog::read_catalog(std::fs::File::open(path)?)?) }).transpose()?;
    let port = args.first().map_or(Ok(8369), |s| s.parse::<u16>())?;
    let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port))?;
    println!("Villa Engine instrument: http://{}", listener.local_addr()?);
    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                if let Err(e) = handle(s,catalog.as_deref()) {
                    eprintln!("instrument connection: {e}");
                }
            }
            Err(e) => eprintln!("instrument accept: {e}"),
        }
    }
    Ok(())
}
