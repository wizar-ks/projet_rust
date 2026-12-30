use std::net::{AddrParseError, IpAddr, SocketAddr, TcpStream};
use std::env::args;
use std::error::Error;
use std::num::ParseIntError;
use std::time::Duration;
fn verification_plage_port(plage_port : &String) -> Result<u16 , ParseIntError>
{
    let verification : u16 = plage_port.parse::<u16>()?;

    Ok(verification)
}

fn port_valide(plage_port : &String) -> Result<u16 , ParseIntError>
{

    match verification_plage_port(plage_port) {
        Ok(port_valide) => {
            Ok(port_valide)
        }
        Err(port_invalide) => {
            println!("{port_invalide}\n");
            println!("{:?}" , mauavise_utilisation());
            Err(port_invalide)
        }
    }
}

fn verification_adresse_ip(adresse_ip : &String) -> Result<IpAddr , AddrParseError>
{
    let verification : IpAddr = adresse_ip.parse::<IpAddr>()?;

    Ok(verification)
}


fn ip_valide(adresse_ip : &String) -> Result<IpAddr , AddrParseError>
{

    match verification_adresse_ip(adresse_ip) {
        Ok(ip_valide) => {
            Ok(ip_valide)
        }
        Err(ip_invalide) =>{
            println!("{ip_invalide}\n");
            println!("{:?}" , mauavise_utilisation());
            Err(ip_invalide)
        }
    }
}

fn mauavise_utilisation(){
    println!("####################mauvaise utilisation################\n\
    utilisation correct : \n\
    cargo run 127.0.0.1 100 200 pour scanner du port 100 à 200\n\
    cargo run 127.0.0.1 100 : pour scanner du port de 0 à 100\n\
    cargo run 127.0.0.1 : pour scanner tout les ports");
}

fn main() -> Result<() , Box<dyn Error>>{

    const SERVICES: &str = include_str!("../data/services.csv");

    println!("#==================================================================#");
    println!("#                                                                  #");
    println!("#                            PORT SCANNER                          #");
    println!("#                                                                  #");
    println!("#==================================================================#\n");

    let mut vecteur_socket : Vec<String> = args().collect();

    let mut plage_port_debut : u16 = 0;
    let mut plage_port_fin: u16 = 0;


    let socket_ip : IpAddr;

    if vecteur_socket.len() == 2
    {
        let adresse_ip = &vecteur_socket[1];
        socket_ip = ip_valide(adresse_ip)?;

        plage_port_fin = 65534;
    }
    else if vecteur_socket.len() == 3 {

        let adresse_ip = &vecteur_socket[1];
        socket_ip = ip_valide(adresse_ip)?;

        let plage_port_vec_fin = &vecteur_socket[2];

        plage_port_fin = port_valide(plage_port_vec_fin)?;

    }

    else if vecteur_socket.len() == 4{

        let adresse_ip = &vecteur_socket[1];
        socket_ip = ip_valide(adresse_ip)?;

        let plage_port_vec_debut = &vecteur_socket[2];

        plage_port_debut = port_valide(plage_port_vec_debut)?;

        let plage_port_vec_fin = &vecteur_socket[3];

        plage_port_fin = port_valide(plage_port_vec_fin)?;

        if plage_port_debut > plage_port_fin{
            println!("le port du début dois être supérieur au port de fin !\n");
            mauavise_utilisation();
            return Ok(());
        }
    }

    else {
        mauavise_utilisation();
        return Ok(());
    }


    while plage_port_debut != plage_port_fin+1 && plage_port_debut != 65535 {

        let socket_port : u16 = plage_port_debut;


        let destination : SocketAddr = SocketAddr::new(socket_ip , socket_port);
        let temps_attente : Duration = Duration::from_millis(2);

        let socket = TcpStream::connect_timeout(&destination , temps_attente);

        if let Ok(port_trouvee) = socket{
            print!("port trouvee : {:?} " , plage_port_debut);

            let mut flag_tcp = 0;

            for ligne in SERVICES.lines()
            {
                let mut colonne_split = ligne.split(',');

                let colonne_1 = colonne_split.next();
                let colonne_2 = colonne_split.next();
                let colonne_3 = colonne_split.next();

                if colonne_2 == Some(plage_port_debut.to_string().as_str()) && colonne_3 == Some("tcp") && flag_tcp == 0
                {

                    match colonne_1 {
                        Some(valeur) => println!("{valeur}"),
                        None => return Ok(())
                    }

                    flag_tcp += 1;
                }

            }

        }

        plage_port_debut += 1;
    }

    Ok(())
}