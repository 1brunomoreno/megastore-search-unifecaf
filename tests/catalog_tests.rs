// Testes unitários e de integração — MegaStore Search System
// Autor: Bruno Moreno Nobre | RA: 136499

use megastore_search::catalog::{Product, ProductCatalog};

fn setup_catalog() -> ProductCatalog {
    let mut catalog = ProductCatalog::new();
    catalog.insert(Product::new(1, "Smartphone Galaxy S23", "Samsung", "Eletrônicos", 3499.99, "Smartphone Android câmera 108MP"));
    catalog.insert(Product::new(2, "Notebook Dell Inspiron", "Dell", "Eletrônicos", 4299.00, "Notebook Intel Core i7 16GB RAM"));
    catalog.insert(Product::new(3, "Camiseta Polo", "Lacoste", "Vestuário", 349.90, "Camiseta polo masculina algodão"));
    catalog.insert(Product::new(4, "Tênis Air Max", "Nike", "Calçados", 699.90, "Tênis corrida amortecimento air"));
    catalog.insert(Product::new(5, "iPhone 15 Pro", "Apple", "Eletrônicos", 7999.00, "Smartphone Apple iOS câmera 48MP"));
    catalog
}

// --- Testes de inserção e recuperação por ID ---

#[test]
fn test_insert_and_get_by_id() {
    let catalog = setup_catalog();
    let product = catalog.get_by_id(1).expect("Produto 1 deve existir");
    assert_eq!(product.id, 1);
    assert!(product.name.contains("galaxy"));
}

#[test]
fn test_get_nonexistent_id_returns_none() {
    let catalog = setup_catalog();
    assert!(catalog.get_by_id(999).is_none());
}

#[test]
fn test_total_products_count() {
    let catalog = setup_catalog();
    assert_eq!(catalog.total_products(), 5);
}

// --- Testes de busca por categoria ---

#[test]
fn test_search_by_category_found() {
    let catalog = setup_catalog();
    let results = catalog.search_by_category("Eletrônicos");
    assert_eq!(results.len(), 3, "Deve encontrar 3 eletrônicos");
}

#[test]
fn test_search_by_category_case_insensitive() {
    let catalog = setup_catalog();
    let r1 = catalog.search_by_category("eletrônicos");
    let r2 = catalog.search_by_category("ELETRÔNICOS");
    assert_eq!(r1.len(), r2.len());
}

#[test]
fn test_search_by_category_not_found() {
    let catalog = setup_catalog();
    let results = catalog.search_by_category("Inexistente");
    assert!(results.is_empty());
}

// --- Testes de busca por marca ---

#[test]
fn test_search_by_brand_found() {
    let catalog = setup_catalog();
    let results = catalog.search_by_brand("Samsung");
    assert_eq!(results.len(), 1);
    assert!(results[0].name.contains("galaxy"));
}

#[test]
fn test_search_by_brand_case_insensitive() {
    let catalog = setup_catalog();
    let r1 = catalog.search_by_brand("apple");
    let r2 = catalog.search_by_brand("Apple");
    assert_eq!(r1.len(), r2.len());
}

// --- Testes de busca por faixa de preço ---

#[test]
fn test_search_by_price_range() {
    let catalog = setup_catalog();
    let results = catalog.search_by_price_range(300.0, 800.0);
    assert!(!results.is_empty());
    for p in &results {
        assert!(p.price >= 300.0 && p.price <= 800.0);
    }
}

#[test]
fn test_search_price_range_no_results() {
    let catalog = setup_catalog();
    let results = catalog.search_by_price_range(0.01, 0.99);
    assert!(results.is_empty());
}

// --- Testes de busca full-text ---

#[test]
fn test_full_text_search_single_term() {
    let catalog = setup_catalog();
    let results = catalog.search_full_text("smartphone");
    assert_eq!(results.len(), 2, "Deve encontrar Galaxy e iPhone");
}

#[test]
fn test_full_text_search_multiple_terms_and() {
    let catalog = setup_catalog();
    let results = catalog.search_full_text("smartphone câmera");
    assert!(!results.is_empty());
    for p in &results {
        assert!(p.name.contains("smartphone") || p.description.contains("câmera") || p.description.contains("smartphone"));
    }
}

#[test]
fn test_full_text_search_empty_query() {
    let catalog = setup_catalog();
    let results = catalog.search_full_text("");
    assert!(results.is_empty());
}

#[test]
fn test_full_text_search_no_results() {
    let catalog = setup_catalog();
    let results = catalog.search_full_text("produto inexistente xyz");
    assert!(results.is_empty());
}

// --- Testes de performance básica ---

#[test]
fn test_large_catalog_insert_and_search() {
    let mut catalog = ProductCatalog::new();
    for i in 0..10_000u64 {
        catalog.insert(Product::new(
            i,
            &format!("Produto {}", i),
            "MarcaX",
            "Categoria Teste",
            (i as f64) * 10.0 + 9.99,
            &format!("Descrição detalhada do produto número {}", i),
        ));
    }
    assert_eq!(catalog.total_products(), 10_000);

    // Busca por ID deve ser O(1)
    let p = catalog.get_by_id(9999).expect("Produto deve existir");
    assert_eq!(p.id, 9999);

    // Busca por categoria deve retornar 10.000 itens
    let results = catalog.search_by_category("categoria teste");
    assert_eq!(results.len(), 10_000);
}
