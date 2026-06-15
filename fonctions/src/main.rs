fn main() {
    println!("Fonctions");

    other_fonction();

    param_fonction(5);

    params_fonction(20, 50);

    afficher_mesure_avec_unite(5, 'h');
}

fn other_fonction() {
    println!("Je suis une autre fonction");
}

fn param_fonction(x: i32) {
    println!("La valeur de x est : {}", x);
}

fn params_fonction(x: i32, y: i32) {
    println!("La valeur de x est : {}", x);
    println!("La valeur de y est : {}", y);
}

fn afficher_mesure_avec_unite(valeur: i32, unite: char) {
    println!("La mesure est : {}{}", valeur, unite);

    fn cinq() -> i32 {
        5
    }

    let a = cinq();

    println!("La valeur de x est : {}", a);
}
