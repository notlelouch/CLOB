use crate::{
    inputs::{CreateOrderInput, DeleteOrder, Side},
    outputs::{CreateOrderResponse, DeleteOrderResponse, Depth},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Serialize, Deserialize)]
pub struct OrderBook {
    bids: HashMap<String, Order>,
    asks: HashMap<String, Order>,
}

#[derive(Serialize, Deserialize)]
pub struct Order {
    pub order_id: String,
    pub price: u32,
    pub quantity: u32,
    pub user_id: u32,
    pub side: Side,
}

static ORDER_ID_COUNTER: AtomicU32 = AtomicU32::new(0);

impl Order {
    pub fn place_order(order_input: CreateOrderInput) -> Order {
        Order {
            order_id: format!("{}", ORDER_ID_COUNTER.fetch_add(1, Ordering::SeqCst)),
            price: order_input.price,
            quantity: order_input.quantity,
            user_id: order_input.user_id,
            side: order_input.side,
        }
    }

    pub fn delete_order(order_details: DeleteOrder) -> DeleteOrderResponse {
        DeleteOrderResponse {
            filled_qty: 0,
            average_price: 0,
        }
    }
}
