use crate::{
    inputs::{CreateOrderInput, DeleteOrder, Side},
    outputs::{CreateOrderResponse, DeleteOrderResponse, Depth},
    routes::create_order,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Serialize, Deserialize)]
pub struct OrderBook {
    pub pair: String,
    bids: HashMap<String, Vec<Order>>,
    asks: HashMap<String, Vec<Order>>,
    order_id_index: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Order {
    pub order_id: String,
    pub price: u32,
    pub quantity: u32,
    pub user_id: u32,
    pub side: Side,
}

static ORDER_ID_COUNTER: AtomicU32 = AtomicU32::new(0);

impl OrderBook {
    pub fn new() -> Self {
        Self {
            pair: String::from(""),
            bids: HashMap::new(),
            asks: HashMap::new(),
            order_id_index: 0,
        }
    }

    pub fn place_order(&mut self, input: CreateOrderInput) -> Order {
        self.order_id_index += 1;

        let order_id = format!("{}-{}", self.pair, self.order_id_index);

        let order = Order {
            order_id: order_id,
            price: input.price,
            quantity: input.quantity,
            user_id: input.user_id,
            side: input.side,
        };

        let book = match order.side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };

        book.entry(order.price.to_string())
            .or_insert_with(Vec::new)
            .push(order.clone());

        order
    }

    pub fn delete_order(order_details: DeleteOrder) -> DeleteOrderResponse {
        DeleteOrderResponse {
            filled_qty: 0,
            average_price: 0,
        }
    }
}
