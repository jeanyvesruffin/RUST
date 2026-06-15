use std::io;

fn main() {
    // Types de nombres entiers

    let supposition: u32 = "42".parse().expect("Pas un nombre !");
    println!("La valeur de supposition est : {}", supposition);

    // Types de nombres à virgule flottante

    let a = 2.0; // f64
    println!("La valeur de a (float) est : {}", a);
    let b: f32 = 3.6; //
    println!("La valeur de b (float) est : {}", b);

    // Les opérations numériques

    // addition
    let somme = 5 + 10;
    println!("La valeur de somme (+) est : {}", somme);
    // soustraction
    let difference = 95.5 - 4.3;
    println!("La valeur de difference (-) est : {}", difference);
    // multiplication
    let produit = 4 * 30;
    println!("La valeur de produit (*) est : {}", produit);
    // division
    let quotient = 56.7 / 32.2;
    println!("La valeur de quotient (/) est : {}", quotient);
    let arrondi = 2 / 3; // retournera 0
    println!("La valeur de arrondi (/) est : {}", arrondi);
    // modulo
    let reste = 43 % 5;
    println!("La valeur de reste (%) est : {}", reste);

    // Le type booléen

    let t = true;
    println!("La valeur de t (bool) est : {}", t);
    let f: bool = false; // avec une annotation de type explicite
    println!("La valeur de f (bool) est : {}", f);

    // Le type caractère

    let c = 'z';
    println!("La valeur de c (char) est : {}", c);
    let z = 'ℤ';
    println!("La valeur de z (char) est : {}", z);
    let chat_aux_yeux_de_coeur = '😻';
    println!(
        "La valeur de chat_aux_yeux_de_coeur (char) est : {}",
        chat_aux_yeux_de_coeur
    );

    // Le type tuple

    let tup: (i32, f64, u8) = (500, 6.4, 1);
    println!("La valeur de tup (tuple) est : {:?}", tup);

    let tup1 = (500, 6.4, 1);
    let (_e, f, _g) = tup1;
    println!("La valeur de y est : {}", f);

    let h: (i32, f64, u8) = (500, 6.4, 1);
    println!("La valeur de h est : {:?}", h);
    let cinq_cents = h.0;
    println!("La valeur de cinq_cents est : {}", cinq_cents);
    let six_virgule_quatre = h.1;
    println!(
        "La valeur de six_virgule_quatre est : {}",
        six_virgule_quatre
    );
    let un = h.2;
    println!("La valeur de un est : {}", un);

    // Le type tableau

    let tableau0: [i32; 5] = [1, 2, 3, 4, 5];
    println!("La valeur de tableau0 est : {:?}", tableau0);
    let tableau1 = [3; 5]; // équivalent à [3, 3, 3, 3, 3]
    println!("La valeur de tableau1 est : {:?}", tableau1);
    let tableau2 = [1, 2, 3, 4, 5]; // équivalent à [3, 3, 3, 3, 3]
    println!("La valeur de tableau2 est : {:?}", tableau2);
    let premier_element = tableau2[0];
    println!("La valeur de premier_element est : {}", premier_element);

    let test = [1, 2, 3, 4, 5];
    println!("Veuillez entrer un indice de tableau.");
    let mut indice = String::new();
    io::stdin()
        .read_line(&mut indice)
        .expect("Échec de la lecture de l'entrée utilisateur");
    let indice: usize = indice
        .trim()
        .parse()
        .expect("L'indice entré n'est pas un nombre");

    let element = test[indice];
    println!(
        "La valeur de l'élément d'indice {} est : {}",
        indice, element
    );



}
