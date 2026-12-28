use std::net::{AddrParseError, IpAddr, SocketAddr};
use std::net::TcpStream;
use std::time::Duration;
use std::io::ErrorKind;
use std::env;
use std::num::ParseIntError;

fn mauvaise_utilisation()
{
    println!("##################### MAUVAISE UTILISATION ! #######################
        \nAdresse_ip : 127.0.0.1\
        \nPort : 80\
        \nExemple utilisation : 127.0.0.1 80");
}


fn main() {
    println!("#==================================================================#");
    println!("#                                                                  #");
    println!("#                            TCP CHECKER                           #");
    println!("#                                                                  #");
    println!("#==================================================================#\n");

    let socket_vec : Vec<String>= env::args().collect();

    if socket_vec.len() != 3
    {
        mauvaise_utilisation();
        return;
    }

    let adresse_ip = &socket_vec[1];
    let port = &socket_vec[2];

    let ip_verif : Result<IpAddr , AddrParseError> = adresse_ip.parse::<IpAddr>();
    let port_verif : Result<u16 , ParseIntError> = port.parse::<u16>();

    let mut socket_ip : IpAddr;
    let mut socket_port : u16;

    match &ip_verif {
        Ok(ip_valide) => {
            socket_ip = *ip_valide;
            println!("ip valide")
        }
        Err(erreur) => {
            println!("{}" , erreur);
            return;
        }
    }

    match &port_verif {
        Ok(port_valide) => {
            socket_port = *port_valide;
            println!("port valide");
        }
        Err(erreur) => {
            println!("{}", erreur);
            return;
        }
    }

    let destination : SocketAddr = SocketAddr::new(socket_ip,socket_port);


    let temps_attente = Duration::from_secs(5);


    let result = TcpStream::connect_timeout(&destination , temps_attente);

    match result {
        Ok(stream) => println!("connexion TCP etablie ! informations : \n : {:?}" , stream),
        Err(error) => {
            match error.kind() {
                ErrorKind::TimedOut => println!("delai dépassé"),
                ErrorKind::ConnectionRefused => println!("connexion refusé"),
                _ => println!("erreur {:?}" , error)
            }
        }
    }
}
