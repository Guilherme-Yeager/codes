impl Solution {
    pub fn find_max_consecutive_ones(nums: Vec<i32>) -> i32 {
        nums.split(|n: &i32 | *n == 0 ).map(|g: &[i32]| g.len()).max().unwrap() as i32
    }
}

/*
    Osso. Por isso, abaixo vai uma explicação:

    .split(|n: &i32 | *n == 0 ) =   vai pegar o array e quebrar ele de acordo com o predicado,
                                    neste caso se o valor de n for 0.
                                    Exemplo:
                                        Para vec![1, 0, 1, 1, 1, 0, 1, 0]
                                        o split entregará um iterador Split -> [1], [1, 1, 1], [1], []

    .map(|g: &[i32]| g.len())   =   vai pegar o iterador e fazer um novo agora com o tamanho dos itens.
                                    Exemplo:
                                        Para [1] [1, 1, 1] [1] []
                                        o map entregará um Map -> 1, 3, 1, 0
    .max()                      =   vai pegar o maior (se houver), retorno em Option.
    .unwrap()                   =   desembrulhar o Option e pegar o Some com o valor máximo,
                                    isto é a resposta (a maior sequência de 1).
    as i32                      =   aquele casting maroto.                                    
*/
