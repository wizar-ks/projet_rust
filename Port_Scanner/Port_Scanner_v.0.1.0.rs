use std::net::{SocketAddr, TcpStream};
use std::env::args;
use std::error::Error;
use std::time::Duration;

fn main() -> Result<() , Box<dyn Error>>{

    println!("#==================================================================#");
    println!("#                                                                  #");
    println!("#                            PORT SCANNER                          #");
    println!("#                                                                  #");
    println!("#==================================================================#\n");

    let vecteur_socket : Vec<String> = args().collect();

    let adresse_ip = &vecteur_socket[1];
    let mut port : u16 = 1;

    let socket_ip = adresse_ip.parse().unwrap();

    while port <= 65535 {

        let socket_port : u16 = port;

        let destination : SocketAddr = SocketAddr::new(socket_ip , socket_port);
        let temps_attente : Duration = Duration::from_millis(2);

        let socket = TcpStream::connect_timeout(&destination , temps_attente);

        if let Ok(port_trouvee) = socket{
            println!("port trouvee : {:?}" , port);
        }


        port += 1;

    }

    Ok(())

}
