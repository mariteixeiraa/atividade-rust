pub fn ordenacao_bolha(lista: &mut [i32]) {
    let n = lista.len();

    if n < 2 {
        return;
    }

    for i in 0..n {
        for j in 0..(n - i - 1) {
            if lista[j] > lista[j + 1] {
                lista.swap(j, j + 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordena_lista() {
        let mut lista = [5, 3, 1, 4, 2];
        ordenacao_bolha(&mut lista);
        assert_eq!(lista, [1, 2, 3, 4, 5]);
    }

    #[test]
    fn lista_vazia() {
        let mut lista: [i32; 0] = [];
        ordenacao_bolha(&mut lista);
        assert_eq!(lista, []);
    }
}
