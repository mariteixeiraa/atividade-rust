pub fn potencias_de_dois(n: u64) -> Vec<u64> {
    let mut resultado = Vec::new();
    let mut i: u64 = 1;

    while i < n {
        resultado.push(i);
        i *= 2;
    }

    resultado
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gera_potencias_de_dois() {
        assert_eq!(potencias_de_dois(16), vec![1, 2, 4, 8]);
    }

    #[test]
    fn quando_n_e_1_retorna_vazio() {
        assert_eq!(potencias_de_dois(1), Vec::<u64>::new());
    }
}