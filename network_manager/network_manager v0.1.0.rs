use std::io;

#[derive(Debug)]
enum Etat{
    EnLigne,
    HorsLigne,
    Maintenance
}
#[derive(Debug)]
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

trait Analyse{
    fn analyse(&self);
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

    fn information_server(&self)
    {
        println!("========information du serveur :  ===========");
        println!("Type de serveur : {}" , self.Type_Server);
        println!("Adresse ip serveur : {}" ,self.Adresse_ip);
        println!("Port du serveur : {:?}", self.Port);
        println!("Etat du serveur : {:?}", self.Etat);
        println!("Risque : {:?}" , self.Risque);
    }

    fn modifier_etat_en_ligne(&mut self) {
        println!("============ Choisir une option d'etat à changer ============
        \nOption 1 : Etat en ligne \
        \nOption 2 : Etat en maintenance\
        \nOption 3 : Etat hors ligne");

        eprint!("choix : ");

        let mut reponse = String::new();

        io::stdin()
            .read_line(&mut reponse)
            .expect("erreur");

        let choix = reponse
            .trim()
            .parse()
            .expect("erreur choisir un nombre");

        match choix {
            1 => self.Etat = Etat::EnLigne,
            2 => self.Etat = Etat::Maintenance,
            3 => self.Etat = Etat::HorsLigne,
            _ => println!("Aucune des options bonnes")
        }
    }

    fn modifier_niveau_risque(&mut self) {

        println!("============ choisir une option de risque à changer ============
        \nOption 1 : risque faible \
        \nOption 2 : risque moyen\
        \nOption 3 : risque haut\
        \nOption 4 : risque critique");

        eprint!("choix : ");

        let mut reponse = String::new();

        io::stdin()
            .read_line(&mut reponse)
            .expect("erreur");

        let choix = reponse
            .trim()
            .parse()
            .expect("erreur choisir un nombre");

        match choix {
            1 => self.Risque = Risque::Faible,
            2 => self.Risque = Risque::Moyen,
            3 => self.Risque = Risque::Haut,
            4 => self.Risque = Risque::Critique,
            _ => println!("Aucune des options bonnes")
        }

    }

    fn verfier_serveur_actif(&self)
    {
        match self.Etat {
            Etat::EnLigne => println!("serveur actif !"),
            Etat::Maintenance => println!("Serveur en maintenance"),
            Etat::HorsLigne => println!("Serveur hors ligne")
        }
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

    serveur.push(Server::new(
        String::from("SSH"),
        String::from("192.168.1.20"),
        Some(22),
        Etat::EnLigne,
        Risque::Moyen
    ));

    //nbr_serveur.push(server_2);

    serveur.push(  Server::new(
        String::from("Database"),
        String::from("192.168.1.30"),
        None,
        Etat::Maintenance,
        Risque::Critique
    ));

    if serveur.is_empty()
    {
        println!("erreur pas de serveur trouvé !");
        return;
    }

    serveur[2].information_server();
    serveur[2].verfier_serveur_actif();

    serveur[2].modifier_niveau_risque();

    serveur[2].information_server();

    serveur[2].verfier_serveur_actif();


    serveur[2].modifier_etat_en_ligne();

    serveur[2].verfier_serveur_actif();

}
