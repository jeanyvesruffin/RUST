fn main() {
    let mut s = String::from("hello");
    s.push_str(", world!"); // push_str() appends a literal to a String
    println!("{}", s);

    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {}, s2 = {}", s1, s2);

    let s = String::from("hello"); // s rentre dans la portée.
    prendre_possession(s); // La valeur de s est déplacée dans la fonction…
                           // … et n'est plus en vigueur à partir d'ici

    let x = 5; // x rentre dans la portée.

    creer_copie(x); // x va être déplacée dans la fonction,
                    // mais i32 est Copy, donc on peut
                    // utiliser x ensuite.

    let s3 = donne_possession(); // donne_possession déplace sa valeur de
                                 // retour dans s1

    let s4 = String::from("hello"); // s2 rentre dans la portée

    let s5 = prend_et_rend(s4); // s2 est déplacée dans
    println!("{} {}", s3, s5); // s2 a été déplacée, donc on ne peut pas l'utiliser ici.

    let s6 = String::from("hello");

    let (s7, taille) = calculer_taille(s6);

    println!("La taille de '{}' est {}.", s7, taille);
} // Ici, x sort de la portée, puis ensuite s. Mais puisque la valeur de s a
  // été déplacée, il ne se passe rien de spécial.

fn calculer_taille(s: String) -> (String, usize) {
    let taille = s.len(); // len() retourne la taille d'une String.

    (s, taille)
}

fn prendre_possession(texte: String) {
    // texte rentre dans la portée.
    println!("{}", texte);
} // Ici, texte sort de la portée et `drop` est appelé. La mémoire est libérée.
fn creer_copie(entier: i32) {
    // entier rentre dans la portée.
    println!("{}", entier);
}
fn donne_possession() -> String {
    // donne_possession va déplacer sa
    // valeur de retour dans la
    // fonction qui l'appelle.

    let texte = String::from("yours"); // texte rentre dans la portée.

    texte // texte est retournée et
          // est déplacée vers le code qui
          // l'appelle.
}

// Cette fonction va prendre une String et en retourne aussi une.
fn prend_et_rend(texte: String) -> String {
    // texte rentre dans la portée.

    texte // texte est retournée et déplacée vers le code qui l'appelle.
}
