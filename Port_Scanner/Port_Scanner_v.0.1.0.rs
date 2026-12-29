use std::net::{AddrParseError, *IpAddr*, *SocketAddr*, TcpStream};
use std::env::args;
use std::error::Error;
use std::num::ParseIntError;
use std::time::Duration;

fn verification_plage_port(plage_port : &String) -> Result<u16 , ParseIntError>
{
    let verification : u16 = plage_port.parse::<u16>()?;

    Ok(verification)
}

fn verification_adresse_ip(adresse_ip : &String) -> Result<*IpAddr *, AddrParseError>
{
    let verification : IpAddr = adresse_ip.parse::<*IpAddr*>()?;

    Ok(verification)
}
fn mauavise_utilisation(){
    println!("####################mauvaise utilisation################\n\
    utilisation correct : \n\
    cargo run 127.0.0.1 100 : pour scanner avec une certaines plages\n\
    cargo run 127.0.0.1 : pour scanner tout les ports");
}
fn main() -> Result<() , Box<dyn Error>>{

    println!("#==================================================================#");
    println!("#                                                                  #");
    println!("#                            PORT SCANNER                          #");
    println!("#                                                                  #");
    println!("#==================================================================#\n");

    let mut vecteur_socket : Vec<String> = args().collect();

    let adresse_ip = &vecteur_socket[1];

    let mut plage_port: u16 = 0;
    let socket_ip : IpAddr;

    match verification_adresse_ip(adresse_ip) {
        Ok(ip_valide) => socket_ip = ip_valide,
        Err(ip_invalide) =>{
            println!("{ip_invalide}\n");
            println!("{:?}" , mauavise_utilisation());
            return Ok(());
        }
    }

    if vecteur_socket.len() == 2
    {
        plage_port = 65535;
    }
    else if vecteur_socket.len() == 3 {

        let plage_port_vec = &vecteur_socket[2];

        match verification_plage_port(plage_port_vec) {
            Ok(port_valide) => plage_port = port_valide,
            Err(port_invalide) => {
                println!("{port_invalide}\n");
                println!("{:?}" , mauavise_utilisation());
                return Ok(());
            }
        }
    }
    else {
        mauavise_utilisation();
    }

    let mut port : u16 = 1;

    while port <= plage_port {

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
