#[derive(Debug)]
struct SupermarketItem {
    name: String,
    price: f64,
}

#[derive(Debug)]
struct ShoppingCart {
    items: Vec<SupermarketItem>,
}

impl ShoppingCart {
    fn traverse_items<F>(&mut self, mut operation: F)
    where
        F: FnMut(&mut SupermarketItem),
    {
        let last_item_index = self.items.len() - 1;
        let mut current_item_index = 0;
        while current_item_index <= last_item_index {
            operation(&mut self.items[current_item_index]);
            current_item_index += 1;
        }
    }

    fn checkout(self, operation: impl FnOnce(ShoppingCart)) {
        operation(self);
    }
}

fn main() {
    let mut shopping_cart = ShoppingCart {
        items: vec![
            SupermarketItem {
                name: "APPLE".to_string(),
                price: 3.99,
            },
            SupermarketItem {
                name: "BANANA".to_string(),
                price: 2.99,
            },
        ],
    };

    shopping_cart.traverse_items(|supermarket_item| {
        supermarket_item.price = supermarket_item.price * 0.85;
    });

    shopping_cart.traverse_items(|supermarket_item| {
        supermarket_item.name = supermarket_item.name.to_lowercase();
    });

    let mut total_price = 0.0;

    shopping_cart.checkout(|mut shopping_cart| {
        println!("{shopping_cart:?}");
        shopping_cart.traverse_items(|cart_item| {
            total_price += cart_item.price;
        });
    });

    println!("{total_price:.2}");
}
