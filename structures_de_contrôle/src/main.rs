fn main() {
    let nombre1 = 3;

    if nombre1 < 5 {
        println!("La condition est vérifiée");
    } else {
        println!("La condition n'est pas vérifiée");
    }

    let nombre2 = 6;

    if nombre2 % 4 == 0 {
        println!("Le nombre est divisible par 4");
    } else if nombre2 % 3 == 0 {
        println!("Le nombre est divisible par 3");
    } else if nombre2 % 2 == 0 {
        println!("Le nombre est divisible par 2");
    } else {
        println!("Le nombre n'est pas divisible par 4, 3 ou 2");
    }
    let condition = true;
    let nombre = if condition { 5 } else { 6 };
    println!("La valeur du nombre est : {}", nombre);

    //Répéter du code avec loop

    let mut compteur = 0;
    'increment: loop {
        println!("compteur = {}", compteur);
        let mut restant = 10;

        loop {
            println!("restant = {}", restant);
            if restant == 9 {
                break;
            }
            if compteur == 2 {
                break 'increment;
            }
            restant -= 1;
        }

        compteur += 1;
    }
    println!("Fin du compteur = {}", compteur);

    let mut compteur2 = 0;
    let resultat = loop {
        compteur2 += 1;

        if compteur2 == 10 {
            break compteur2 * 2;
        }
    };

    println!("Le résultat est {}", resultat);

    //Les boucles conditionnelles avec while

    let mut nombre_t = 3;
    while nombre_t != 0 {
        println!("{} !", nombre_t);

        nombre_t -= 1;
    }

    println!("DÉCOLLAGE !!!");

    // Boucler dans une collection avec for
    let u = [10, 20, 30, 40, 50];
    let mut indice1 = 0;

    while indice1 < 5 {
        println!("La valeur est : {}", u[indice1]);

        indice1 += 1;
    }

    let element_list = [10, 20, 30, 40, 50];

    for element in element_list {
        println!("La valeur est : {}", element);
    }

    for nombrex in (1..4).rev() {
        println!("{} !", nombrex);
    }
    println!("DÉCOLLAGE !!!");
}
