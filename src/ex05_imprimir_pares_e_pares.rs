pub fn imprimir_pares_e_pares(lista: &[i32]) -> (Vec<i32>, Vec<(i32, i32)>) {
    let mut elementos = Vec::new();
    let mut pares = Vec::new();

    for &x in lista {
        elementos.push(x);
    }

    for &x in lista {
        for &y in lista {
            pares.push((x, y));
        }
    }

    (elementos, pares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retorna_elementos_e_pares() {
        let (elementos, pares) = imprimir_pares_e_pares(&[1, 2]);

        assert_eq!(elementos, vec![1, 2]);
        assert_eq!(pares, vec![(1, 1), (1, 2), (2, 1), (2, 2)]);
    }
}