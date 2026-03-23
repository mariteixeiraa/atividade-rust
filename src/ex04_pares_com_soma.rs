pub fn pares_com_soma(lista: &[i32], alvo: i32) -> Vec<(i32, i32)> {
    let mut pares = Vec::new();

    for i in 0..lista.len() {
        for j in (i + 1)..lista.len() {
            if lista[i] + lista[j] == alvo {
                pares.push((lista[i], lista[j]));
            }
        }
    }

    pares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encontra_pares_com_soma() {
        let resultado = pares_com_soma(&[1, 2, 3, 4, 5], 6);
        assert_eq!(resultado, vec![(1, 5), (2, 4)]);
    }

    #[test]
    fn nao_encontra_pares() {
        let resultado = pares_com_soma(&[1, 2, 3], 10);
        assert!(resultado.is_empty());
    }
}