use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

struct SistemaBusca {
    catalogo: HashMap<u32, Produto>,
    recomendacoes: HashMap<u32, Vec<u32>>,
}

impl SistemaBusca {
    fn novo() -> Self {
        SistemaBusca {
            catalogo: HashMap::new(),
            recomendacoes: HashMap::new(),
        }
    }

    fn adicionar_produto(&mut self, p: Produto) {
        self.catalogo.insert(p.id, p);
    }

    fn conectar_produtos(&mut self, id1: u32, id2: u32) {
        self.recomendacoes.entry(id1).or_insert(Vec::new()).push(id2);
        self.recomendacoes.entry(id2).or_insert(Vec::new()).push(id1);
    }

    fn buscar_e_recomendar(&self, id: u32) {
        if let Some(produto) = self.catalogo.get(&id) {
            println!("Produto encontrado: {} - R${}", produto.nome, produto.preco);
            
            if let Some(relacionados) = self.recomendacoes.get(&id) {
                println!("Quem viu este produto também se interessou por:");
                for &rel_id in relacionados {
                    if let Some(p_rel) = self.catalogo.get(&rel_id) {
                        println!(" -> {}", p_rel.nome);
                    }
                }
            }
        } else {
            println!("Produto não encontrado.");
        }
    }
}

fn main() {
    let mut sistema = SistemaBusca::novo();

    sistema.adicionar_produto(Produto { id: 101, nome: "Smartphone X".to_string(), preco: 4500.0 });
    sistema.adicionar_produto(Produto { id: 102, nome: "Carregador Rápido".to_string(), preco: 150.0 });
    sistema.adicionar_produto(Produto { id: 103, nome: "Capa de Silicone".to_string(), preco: 80.0 });

    sistema.conectar_produtos(101, 102);
    sistema.conectar_produtos(101, 103);

    sistema.buscar_e_recomendar(101);
}
