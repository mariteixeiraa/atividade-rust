pub fn verificar_primeiro(lista: &[i32]) -> Option<i32> {
    if lista.is_empty() {
        None
    } else {
        Some(lista[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retorna_primeiro_elemento() {
        assert_eq!(verificar_primeiro(&[10, 20, 30]), Some(10));
    }

    #[test]
    fn retorna_none_quando_lista_vazia() {
        assert_eq!(verificar_primeiro(&[]), None);
    }
}