# TrabalhoRustUnifecaf

# MegaStore - Sistema de Recomendação e Busca 🛒

Este repositório contém a Prova de Conceito (PoC) desenvolvida para resolver os problemas de lentidão e imprecisão no sistema de buscas da **MegaStore**. A solução foca em escalabilidade e performance utilizando a linguagem Rust.

## O Desafio
A MegaStore enfrentava dificuldades para gerenciar milhões de produtos. O objetivo deste projeto foi implementar uma estrutura que permitisse:
1.  **Busca Instantânea:** Localizar produtos por ID em tempo constante.
2.  **Motor de Recomendação:** Sugerir produtos relacionados através de conexões lógicas (Grafos).

## Decisões Técnicas

### 1. Indexação com `HashMap`
Para garantir que a busca não fique lenta conforme o catálogo cresce, utilizei a estrutura de **Tabela Hash**. Isso permite que o acesso ao produto tenha complexidade **O(1)**, independentemente de haver 100 ou 1 milhão de itens.

### 2. Modelagem com Grafos
As recomendações de "Quem comprou este, também viu este" foram modeladas em um **Grafo** utilizando **Listas de Adjacência**. 
* **Vértices:** Representam os produtos.
* **Arestas:** Representam a relação de afinidade entre eles.
Essa abordagem é mais eficiente em memória do que uma matriz de adjacência para catálogos de varejo.

### 3. Por que Rust?
A escolha da linguagem Rust deve-se à segurança de memória (evitando *memory leaks*) e à performance comparável ao C++, garantindo que o sistema suporte o alto volume de requisições simultâneas do e-commerce.

##  Como Rodar o Projeto

Certifique-se de ter o [Rust e Cargo](https://rustup.rs/) instalados em sua máquina.
