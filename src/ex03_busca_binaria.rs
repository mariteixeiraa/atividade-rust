pub fn busca_binaria(lista: &[i32], alvo: i32) -> Option<usize> {
    if lista.is_empty() {
        return None;
    }

    let mut esquerda: isize = 0;
    let mut direita: isize = lista.len() as isize - 1;

    while esquerda <= direita {
        let meio = (esquerda + direita) / 2;
        let indice = meio as usize;

        if lista[indice] == alvo {
            return Some(indice);
        } else if lista[indice] < alvo {
            esquerda = meio + 1;
        } else {
            direita = meio - 1;
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encontra_elemento() {
        assert_eq!(busca_binaria(&[1, 2, 3, 4, 5], 4), Some(3));
    }

    #[test]
    fn nao_encontra_elemento() {
        assert_eq!(busca_binaria(&[1, 2, 3, 4, 5], 8), None);
    }

    #[test]
    fn lista_vazia() {
        assert_eq!(busca_binaria(&[], 1), None);
    }
}