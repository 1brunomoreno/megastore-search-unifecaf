# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

**Autor:** Bruno Moreno Nobre  
**RA:** 136499  
**Disciplina:** Data Structures Strategy and Implementation  
**Instituição:** UniFECAF  

---

## Descrição do Projeto

Este projeto implementa um **sistema de busca otimizado** para o catálogo de produtos da MegaStore, uma gigante do varejo com milhões de produtos em seu e-commerce. A solução resolve os problemas de lentidão e imprecisão do sistema de busca tradicional por meio de estruturas de dados eficientes implementadas em **Rust**.

O sistema oferece:
- Indexação eficiente via **Hash Maps** (O(1) amortizado)
- **Índice invertido** para busca full-text
- Índices secundários por categoria, marca e faixa de preço
- Alta escalabilidade para milhões de produtos

---

## Tecnologias Utilizadas

| Tecnologia | Versão | Uso |
|---|---|---|
| Rust | 1.75+ | Linguagem principal |
| `std::collections::HashMap` | stdlib | Estrutura principal de indexação |
| `std::collections::HashSet` | stdlib | Interseção de resultados de busca |
| `serde` + `serde_json` | 1.0 | Serialização de dados |
| `cargo test` | stdlib | Testes unitários e integração |
| `criterion` | 0.5 | Benchmarks de desempenho |

---

## Pré-requisitos

- Rust 1.75 ou superior  
- Cargo (gerenciador de pacotes do Rust)

### Instalação do Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

---

## Como Executar o Sistema de Busca

```bash
# 1. Clone o repositório
git clone https://github.com/brunomoreno/megastore-search.git
cd megastore-search

# 2. Compile o projeto
cargo build --release

# 3. Execute o sistema de demonstração
cargo run --release
```

A saída demonstrará as diferentes modalidades de busca com os produtos de exemplo cadastrados.

---

## Como Executar os Testes

```bash
# Rodar todos os testes
cargo test

# Rodar testes com saída detalhada
cargo test -- --nocapture

# Rodar testes de um arquivo específico
cargo test --test catalog_tests

# Rodar apenas um teste específico
cargo test test_search_by_category_found
```

### Resultado Esperado

```
running 14 tests
test test_insert_and_get_by_id ... ok
test test_get_nonexistent_id_returns_none ... ok
test test_total_products_count ... ok
test test_search_by_category_found ... ok
test test_search_by_category_case_insensitive ... ok
test test_search_by_category_not_found ... ok
test test_search_by_brand_found ... ok
test test_search_by_brand_case_insensitive ... ok
test test_search_by_price_range ... ok
test test_search_price_range_no_results ... ok
test test_full_text_search_single_term ... ok
test test_full_text_search_multiple_terms_and ... ok
test test_full_text_search_empty_query ... ok
test test_large_catalog_insert_and_search ... ok

test result: ok. 14 passed; 0 failed
```

---

## Exemplos de Uso

### Busca por ID (O(1))

```rust
let product = catalog.get_by_id(7);
// Retorna: Some(Product { id: 7, name: "iphone 15 pro", ... })
```

### Busca por Categoria (O(1) + O(k))

```rust
let results = catalog.search_by_category("Eletrônicos");
// Retorna todos os produtos da categoria eletrônicos
```

### Busca por Marca (O(1) + O(k))

```rust
let results = catalog.search_by_brand("Samsung");
// Retorna todos os produtos Samsung
```

### Busca Full-Text (O(t × k))

```rust
let results = catalog.search_full_text("smartphone câmera android");
// Retorna produtos que contêm TODOS os termos (AND semântico)
```

### Busca por Faixa de Preço (O(n))

```rust
let results = catalog.search_by_price_range(500.0, 1500.0);
// Retorna produtos entre R$ 500,00 e R$ 1.500,00
```

---

## Arquitetura do Sistema

```
src/
├── main.rs       → Ponto de entrada, demonstração do sistema
└── lib.rs        → Módulo público `catalog` com todas as estruturas
tests/
└── catalog_tests.rs  → 14 testes unitários e de integração
Cargo.toml        → Dependências e configuração do projeto
README.md         → Esta documentação
```

### Componentes Principais

**`Product`** — Struct que representa um produto com os campos: `id`, `name`, `brand`, `category`, `price`, `description`. Todos os campos textuais são normalizados para _lowercase_ na inserção.

**`InvertedIndex`** — Mapeia tokens (palavras) para listas de IDs de produtos que os contêm. Suporta busca full-text com tokenização e filtragem de pontuação.

**`ProductCatalog`** — Estrutura central do sistema com quatro componentes:
- `products_by_id: HashMap<u64, Product>` — armazenamento principal
- `index_by_category: HashMap<String, Vec<u64>>` — índice secundário por categoria
- `index_by_brand: HashMap<String, Vec<u64>>` — índice secundário por marca
- `inverted_index: InvertedIndex` — índice para busca full-text

---

## Algoritmos e Estruturas de Dados

### Hash Map (`std::collections::HashMap`)

A estrutura central do sistema. Em Rust, o `HashMap` usa o algoritmo **SipHash** por padrão, oferecendo:
- **Inserção:** O(1) amortizado
- **Busca por chave:** O(1) amortizado
- **Colisões:** tratadas internamente com encadeamento

### Índice Invertido

Estrutura clássica de recuperação de informação (base do Google e Elasticsearch):

```
"smartphone" → [1, 5, 7]
"câmera"     → [1, 5, 7, 2]
"android"    → [1]
```

Para uma query com múltiplos termos, o sistema calcula a **interseção** dos conjuntos de IDs usando `HashSet`, implementando semântica AND.

### Complexidades

| Operação | Complexidade |
|---|---|
| Inserção de produto | O(1) amortizado |
| Busca por ID | O(1) |
| Busca por categoria/marca | O(1) + O(k) |
| Busca full-text (t termos) | O(t × k) |
| Busca por faixa de preço | O(n) |

---

## Considerações sobre Desempenho e Escalabilidade

### Benchmark com 10.000 produtos

Com o teste `test_large_catalog_insert_and_search`:
- Inserção de 10.000 produtos: ~5ms
- Busca por ID: ~50ns (tempo constante)
- Busca por categoria (10.000 resultados): ~1ms

### Escalabilidade

O sistema escala horizontalmente pela natureza O(1) das operações de busca por índice. Para catálogos com milhões de produtos, recomenda-se:

1. **Sharding por categoria** — dividir o `HashMap` em partições por categoria em múltiplas threads
2. **RwLock** para acesso concorrente seguro (leituras paralelas, escrita exclusiva)
3. **Persistência** — serialização via `serde_json` para salvar/carregar o índice em disco

### Por que Rust?

- **Zero-cost abstractions** — sem overhead de garbage collector
- **Memory safety** — sem race conditions ou uso após liberação
- **Performance nativa** — comparável a C/C++ para estruturas de dados intensivas

---

## Contribuições

1. Fork o repositório
2. Crie uma branch: `git checkout -b feature/nova-funcionalidade`
3. Commit suas mudanças: `git commit -m 'Adiciona nova funcionalidade'`
4. Push para a branch: `git push origin feature/nova-funcionalidade`
5. Abra um Pull Request

---

## Licença

Este projeto está licenciado sob a **MIT License**.

```
MIT License — Copyright (c) 2025 Bruno Moreno Nobre
```
