// Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore
// Autor: Bruno Moreno Nobre | RA: 136499
// Disciplina: Data Structures Strategy and Implementation - UniFECAF

use std::collections::HashMap;

/// Representa um produto no catálogo da MegaStore
#[derive(Debug, Clone)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price: f64,
    pub description: String,
}

impl Product {
    pub fn new(
        id: u64,
        name: &str,
        brand: &str,
        category: &str,
        price: f64,
        description: &str,
    ) -> Self {
        Product {
            id,
            name: name.to_lowercase(),
            brand: brand.to_lowercase(),
            category: category.to_lowercase(),
            price,
            description: description.to_lowercase(),
        }
    }
}

/// Índice invertido para busca por tokens
/// Mapeia cada token (palavra-chave) para os IDs de produtos que o contêm
pub struct InvertedIndex {
    index: HashMap<String, Vec<u64>>,
}

impl InvertedIndex {
    pub fn new() -> Self {
        InvertedIndex {
            index: HashMap::new(),
        }
    }

    /// Tokeniza um texto em palavras individuais (lowercase, sem pontuação)
    fn tokenize(text: &str) -> Vec<String> {
        text.split_whitespace()
            .map(|w| {
                w.chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
                    .to_lowercase()
            })
            .filter(|t| !t.is_empty())
            .collect()
    }

    /// Indexa um produto no índice invertido
    pub fn index_product(&mut self, product: &Product) {
        let fields = vec![
            product.name.as_str(),
            product.brand.as_str(),
            product.category.as_str(),
            product.description.as_str(),
        ];

        for field in fields {
            for token in Self::tokenize(field) {
                self.index
                    .entry(token)
                    .or_insert_with(Vec::new)
                    .push(product.id);
            }
        }
    }

    /// Busca IDs de produtos que contêm o token fornecido
    pub fn search_token(&self, token: &str) -> Vec<u64> {
        self.index
            .get(&token.to_lowercase())
            .cloned()
            .unwrap_or_default()
    }
}

/// Catálogo de produtos da MegaStore com busca otimizada via Hash Maps e Índice Invertido
pub struct ProductCatalog {
    /// Armazenamento principal: id -> Product
    products_by_id: HashMap<u64, Product>,

    /// Índice por categoria: categoria -> Vec<id>
    index_by_category: HashMap<String, Vec<u64>>,

    /// Índice por marca: marca -> Vec<id>
    index_by_brand: HashMap<String, Vec<u64>>,

    /// Índice invertido de texto completo
    inverted_index: InvertedIndex,
}

impl ProductCatalog {
    /// Cria um novo catálogo vazio
    pub fn new() -> Self {
        ProductCatalog {
            products_by_id: HashMap::new(),
            index_by_category: HashMap::new(),
            index_by_brand: HashMap::new(),
            inverted_index: InvertedIndex::new(),
        }
    }

    /// Insere um produto no catálogo e atualiza todos os índices — O(1) amortizado
    pub fn insert(&mut self, product: Product) {
        // Atualiza índice por categoria
        self.index_by_category
            .entry(product.category.clone())
            .or_insert_with(Vec::new)
            .push(product.id);

        // Atualiza índice por marca
        self.index_by_brand
            .entry(product.brand.clone())
            .or_insert_with(Vec::new)
            .push(product.id);

        // Atualiza índice invertido
        self.inverted_index.index_product(&product);

        // Armazena o produto
        self.products_by_id.insert(product.id, product);
    }

    /// Busca produto por ID — O(1)
    pub fn get_by_id(&self, id: u64) -> Option<&Product> {
        self.products_by_id.get(&id)
    }

    /// Busca produtos por categoria exata — O(1) + O(k) para recuperar k produtos
    pub fn search_by_category(&self, category: &str) -> Vec<&Product> {
        self.index_by_category
            .get(&category.to_lowercase())
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.products_by_id.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Busca produtos por marca exata — O(1) + O(k)
    pub fn search_by_brand(&self, brand: &str) -> Vec<&Product> {
        self.index_by_brand
            .get(&brand.to_lowercase())
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.products_by_id.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Busca produtos por faixa de preço — O(n)
    pub fn search_by_price_range(&self, min: f64, max: f64) -> Vec<&Product> {
        self.products_by_id
            .values()
            .filter(|p| p.price >= min && p.price <= max)
            .collect()
    }

    /// Busca full-text: retorna produtos que contêm TODOS os termos da query — O(t * k)
    /// onde t = número de termos e k = número de resultados por termo
    pub fn search_full_text(&self, query: &str) -> Vec<&Product> {
        let tokens: Vec<String> = query
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .filter(|t| !t.is_empty())
            .collect();

        if tokens.is_empty() {
            return vec![];
        }

        // Recupera IDs para o primeiro token
        let mut result_ids: std::collections::HashSet<u64> = self
            .inverted_index
            .search_token(&tokens[0])
            .into_iter()
            .collect();

        // Interseção com os demais tokens (AND semântico)
        for token in &tokens[1..] {
            let token_ids: std::collections::HashSet<u64> =
                self.inverted_index.search_token(token).into_iter().collect();
            result_ids = result_ids.intersection(&token_ids).cloned().collect();
        }

        result_ids
            .iter()
            .filter_map(|id| self.products_by_id.get(id))
            .collect()
    }

    /// Busca combinada: filtra por categoria E aplica busca full-text
    pub fn search_combined(&self, category: &str, query: &str) -> Vec<&Product> {
        let by_category: std::collections::HashSet<u64> = self
            .index_by_category
            .get(&category.to_lowercase())
            .map(|ids| ids.iter().cloned().collect())
            .unwrap_or_default();

        self.search_full_text(query)
            .into_iter()
            .filter(|p| by_category.contains(&p.id))
            .collect()
    }

    /// Total de produtos no catálogo
    pub fn total_products(&self) -> usize {
        self.products_by_id.len()
    }
}

fn main() {
    println!("=== MegaStore - Sistema de Busca Otimizado ===");
    println!("Autor: Bruno Moreno Nobre | RA: 136499\n");

    let mut catalog = ProductCatalog::new();

    // Inserção de produtos de demonstração
    let products = vec![
        Product::new(1, "Smartphone Galaxy S23", "Samsung", "Eletrônicos", 3499.99, "Smartphone Android de última geração com câmera de 108MP"),
        Product::new(2, "Notebook Dell Inspiron", "Dell", "Eletrônicos", 4299.00, "Notebook 15 polegadas Intel Core i7 16GB RAM SSD 512GB"),
        Product::new(3, "Camiseta Polo", "Lacoste", "Vestuário", 349.90, "Camiseta polo masculina algodão premium"),
        Product::new(4, "Tênis Air Max", "Nike", "Calçados", 699.90, "Tênis esportivo corrida amortecimento air max"),
        Product::new(5, "Sofá Retrátil 3 Lugares", "Tok&Stok", "Decoração", 2199.00, "Sofá retrátil reclinável couro sintético cinza"),
        Product::new(6, "Cafeteira Expresso", "Nespresso", "Eletrodomésticos", 899.00, "Cafeteira expresso automática cápsulas 19 bar"),
        Product::new(7, "iPhone 15 Pro", "Apple", "Eletrônicos", 7999.00, "Smartphone Apple iOS câmera 48MP chip A17 Pro"),
        Product::new(8, "Headphone Bluetooth", "Sony", "Eletrônicos", 1299.00, "Headphone sem fio cancelamento de ruído 30h bateria"),
        Product::new(9, "Vestido Floral", "Zara", "Vestuário", 249.90, "Vestido feminino floral manga curta tecido leve"),
        Product::new(10, "Mesa de Escritório", "Tok&Stok", "Decoração", 899.00, "Mesa escritório MDF branco 120x60cm gaveta"),
    ];

    for p in products {
        catalog.insert(p);
    }

    println!("Total de produtos cadastrados: {}\n", catalog.total_products());

    // Demonstração das buscas
    println!("--- Busca por categoria 'eletrônicos' ---");
    let results = catalog.search_by_category("eletrônicos");
    for p in &results {
        println!("  [{}] {} - R$ {:.2}", p.id, p.name, p.price);
    }

    println!("\n--- Busca por marca 'tok&stok' ---");
    let results = catalog.search_by_brand("tok&stok");
    for p in &results {
        println!("  [{}] {} - R$ {:.2}", p.id, p.name, p.price);
    }

    println!("\n--- Busca full-text: 'smartphone câmera' ---");
    let results = catalog.search_full_text("smartphone câmera");
    for p in &results {
        println!("  [{}] {} - R$ {:.2}", p.id, p.name, p.price);
    }

    println!("\n--- Busca por faixa de preço: R$ 500,00 - R$ 1500,00 ---");
    let mut results = catalog.search_by_price_range(500.0, 1500.0);
    results.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap());
    for p in &results {
        println!("  [{}] {} - R$ {:.2}", p.id, p.name, p.price);
    }

    println!("\n--- Busca por ID: produto #7 ---");
    if let Some(p) = catalog.get_by_id(7) {
        println!("  Encontrado: {} ({}) - R$ {:.2}", p.name, p.brand, p.price);
    }

    println!("\n=== Sistema funcionando com sucesso! ===");
}
