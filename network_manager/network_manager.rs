use std::arch::x86_64::_lzcnt_u32;
use log::error;
use std::fmt::Display;

enum Etat{
    EnLigne,
    HorsLigne,
    Maintenance
}

enum Risque{
    Faible,
    Moyen,
    Haut,
    Critique
}

struct Server{
    Type_Server : String,
    Adresse_ip : String,
    Port : Option<i32>,
    Etat : Etat,
    Risque : Risque
}

impl Server{
    fn new(type_server : String , adresse_ip : String ,
           port : Option<i32> , etat : Etat , risque : Risque) -> Self{
        Self{
            Type_Server: type_server,
            Adresse_ip : adresse_ip,
            Port : port,
            Etat : etat,
            Risque : risque
        }
    }
}

fn NbrServer(server : Vec<Server>) -> Result<String , String>
{
    match server.len() {
        0 => Err(String::from("0 serveur trouvé")),
        _ => Ok(format!("{} Serveur trouvé" , server.len()))
    }
}

fn main() {

    let mut serveur = Vec::new();

    serveur.push(Server::new(
        String::from("Web"),
        String::from("192.168.1.10"),
        Some(443),
        Etat::EnLigne,
        Risque::Faible
    ));

    //nbr_serveur.push(server_1);

    let server_2 = Server::new(
        String::from("SSH"),
        String::from("192.168.1.20"),
        Some(22),
        Etat::EnLigne,
        Risque::Moyen
    );

    //nbr_serveur.push(server_2);

    let server_3 = Server::new(
        String::from("Database"),
        String::from("192.168.1.30"),
        None,
        Etat::Maintenance,
        Risque::Critique
    );

    //nbr_serveur.push(server_3);

    let len_server = NbrServer(nbr_serveur);

    println!("{:?}" , len_server);

}
