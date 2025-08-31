//use actix_web::{HttpResponse, Responder, delete, get, post, web::{Data,Json};
use crate::{
    inputs::{CreateOrderInput, DeleteOrder},
    orderbook::{Order, OrderBook},
    outputs::{CreateOrderResponse, DeleteOrderResponse, Depth},
};
use actix_web::{
    HttpResponse, Responder, delete, get, post,
    web::{Data, Json},
};
use std::sync::Arc;
use std::sync::Mutex;
#[post("/order")]
pub async fn create_order(
    orderbook: Data<Arc<Mutex<OrderBook>>>,
    body: Json<CreateOrderInput>,
) -> impl Responder {
    //let price = body.0.price;
    //let quantity = body.0.quantity;
    //let user_id = body.0.user_id;
    //let side = body.0.side;

    // maintain orderbook logic
    let mut orderbook = orderbook.lock().unwrap();
    //let placed_order = OrderBook::place_order(body.0);
    let placed_order = orderbook.place_order(body.0);

    return HttpResponse::Ok().json(CreateOrderResponse {
        order_id: String::from(placed_order.order_id), //order_id: String::from("ads"),
    });
}

#[delete("/order")]
pub async fn delete_order(Json(body): Json<DeleteOrder>) -> impl Responder {
    let order_id = body.order_id;
    let user_id = body.user_id;
    HttpResponse::Ok().json(DeleteOrderResponse {
        filled_qty: 0,
        average_price: 100,
    })
}

#[get("/depth")]
pub async fn get_depth() -> impl Responder {
    HttpResponse::Ok().json(Depth {
        bids: vec![],
        asks: vec![],
        last_update_id: String::from("adsa"),
    })
}
