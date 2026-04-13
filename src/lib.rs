// lib.rs — expõe os módulos públicos para testes de integração
// Autor: Bruno Moreno Nobre | RA: 136499

pub mod catalog {
    use std::collections::HashMap;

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
        pub fn new(id: u64, name: &str, brand: &str, category: &str, price: f64, description: &str) -> Self {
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

    pub struct InvertedIndex {
        index: HashMap<String, Vec<u64>>,
    }

    impl InvertedIndex {
        pub fn new() -> Self { InvertedIndex { index: HashMap::new() } }

        fn tokenize(text: &str) -> Vec<String> {
            text.split_whitespace()
                .map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase())
                .filter(|t| !t.is_empty())
                .collect()
        }

        pub fn index_product(&mut self, product: &Product) {
            for field in &[product.name.as_str(), product.brand.as_str(), product.category.as_str(), product.description.as_str()] {
                for token in Self::tokenize(field) {
                    self.index.entry(token).or_insert_with(Vec::new).push(product.id);
                }
            }
        }

        pub fn search_token(&self, token: &str) -> Vec<u64> {
            self.index.get(&token.to_lowercase()).cloned().unwrap_or_default()
        }
    }

    pub struct ProductCatalog {
        pub products_by_id: HashMap<u64, Product>,
        pub index_by_category: HashMap<String, Vec<u64>>,
        pub index_by_brand: HashMap<String, Vec<u64>>,
        pub inverted_index: InvertedIndex,
    }

    impl ProductCatalog {
        pub fn new() -> Self {
            ProductCatalog {
                products_by_id: HashMap::new(),
                index_by_category: HashMap::new(),
                index_by_brand: HashMap::new(),
                inverted_index: InvertedIndex::new(),
            }
        }

        pub fn insert(&mut self, product: Product) {
            self.index_by_category.entry(product.category.clone()).or_insert_with(Vec::new).push(product.id);
            self.index_by_brand.entry(product.brand.clone()).or_insert_with(Vec::new).push(product.id);
            self.inverted_index.index_product(&product);
            self.products_by_id.insert(product.id, product);
        }

        pub fn get_by_id(&self, id: u64) -> Option<&Product> { self.products_by_id.get(&id) }

        pub fn search_by_category(&self, category: &str) -> Vec<&Product> {
            self.index_by_category.get(&category.to_lowercase())
                .map(|ids| ids.iter().filter_map(|id| self.products_by_id.get(id)).collect())
                .unwrap_or_default()
        }

        pub fn search_by_brand(&self, brand: &str) -> Vec<&Product> {
            self.index_by_brand.get(&brand.to_lowercase())
                .map(|ids| ids.iter().filter_map(|id| self.products_by_id.get(id)).collect())
                .unwrap_or_default()
        }

        pub fn search_by_price_range(&self, min: f64, max: f64) -> Vec<&Product> {
            self.products_by_id.values().filter(|p| p.price >= min && p.price <= max).collect()
        }

        pub fn search_full_text(&self, query: &str) -> Vec<&Product> {
            let tokens: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).filter(|t| !t.is_empty()).collect();
            if tokens.is_empty() { return vec![]; }
            let mut result_ids: std::collections::HashSet<u64> = self.inverted_index.search_token(&tokens[0]).into_iter().collect();
            for token in &tokens[1..] {
                let token_ids: std::collections::HashSet<u64> = self.inverted_index.search_token(token).into_iter().collect();
                result_ids = result_ids.intersection(&token_ids).cloned().collect();
            }
            result_ids.iter().filter_map(|id| self.products_by_id.get(id)).collect()
        }

        pub fn total_products(&self) -> usize { self.products_by_id.len() }
    }
}
