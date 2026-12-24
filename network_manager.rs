fn main() {
    let ports = vec![21, 22, 80, 443, 445];

    let resultat: Vec<i32> = ports
        .into_iter()
        .filter(|port| *port >= 80)
        .collect();

    println!("{:?}", resultat);
}
