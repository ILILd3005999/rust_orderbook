use std::collections::BTreeMap;
use crate::interfaces::{OrderBook, Price, Quantity, Side, Update};

pub struct OrderBookImpl {
    bids: BTreeMap<Price, Quantity>,
    asks: BTreeMap<Price, Quantity>,
    spread: Option<(Price, Price)>, 
}

impl OrderBook for OrderBookImpl {
    fn new() -> Self {
        Self { 
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            spread: None,
        }
    }

    #[inline(always)]
    fn apply_update(&mut self, update: Update) {
        match update {
            Update::Set { price, quantity, side } => {
                match (quantity == 0, side) {
                    (true, Side::Bid) => {
                        self.bids.remove(&price);
                        if self.spread.map_or(false, |(bid, _)| bid == price) {
                            let new_bid = self.bids.last_key_value().map(|(p, _)| *p);
                            self.spread = match (new_bid, self.spread) {
                                (Some(bid), Some((_, ask))) => Some((bid, ask)),
                                _ => None,
                            };
                        }
                    }
                    (true, Side::Ask) => {
                        self.asks.remove(&price);
                        if self.spread.map_or(false, |(_, ask)| ask == price) {
                            let new_ask = self.asks.first_key_value().map(|(p, _)| *p);
                            self.spread = match (self.spread, new_ask) {
                                (Some((bid, _)), Some(ask)) => Some((bid, ask)),
                                _ => None,
                            };
                        }
                    }
                    (false, Side::Bid) => {
                        self.bids.insert(price, quantity);
                        self.spread = match self.spread {
                            Some((bid, ask)) if price > bid => Some((price, ask)),
                            Some(s) => Some(s),
                            None => self.asks.first_key_value().map(|(ask, _)| (price, *ask)),
                        };
                    }
                    (false, Side::Ask) => {
                        self.asks.insert(price, quantity);
                        self.spread = match self.spread {
                            Some((bid, ask)) if price < ask => Some((bid, price)),
                            Some(s) => Some(s),
                            None => self.bids.last_key_value().map(|(bid, _)| (*bid, price)),
                        };
                    }
                }
            }
            Update::Remove { price, side } => {
                match side {
                    Side::Bid => {
                        self.bids.remove(&price);
                        if self.spread.map_or(false, |(bid, _)| bid == price) {
                            let new_bid = self.bids.last_key_value().map(|(p, _)| *p);
                            self.spread = match (new_bid, self.spread) {
                                (Some(bid), Some((_, ask))) => Some((bid, ask)),
                                _ => None,
                            };
                        }
                    }
                    Side::Ask => {
                        self.asks.remove(&price);
                        if self.spread.map_or(false, |(_, ask)| ask == price) {
                            let new_ask = self.asks.first_key_value().map(|(p, _)| *p);
                            self.spread = match (self.spread, new_ask) {
                                (Some((bid, _)), Some(ask)) => Some((bid, ask)),
                                _ => None,
                            };
                        }
                    }
                }
            }
        }
    }

    #[inline(always)]
    fn get_spread(&self) -> Option<Price> {
        self.spread.map(|(bid, ask)| ask - bid)
    }

    #[inline(always)]
    fn get_best_bid(&self) -> Option<Price> {
        self.spread.map(|(bid, _)| bid)
    }

    #[inline(always)]
    fn get_best_ask(&self) -> Option<Price> {
        self.spread.map(|(_, ask)| ask)
    }

    #[inline(always)]
    fn get_quantity_at(&self, price: Price, side: Side) -> Option<Quantity> {
        match side {
            Side::Bid => self.bids.get(&price).copied(),
            Side::Ask => self.asks.get(&price).copied(),
        }
    }

    fn get_top_levels(&self, side: Side, n: usize) -> Vec<(Price, Quantity)> {
        match side {
            Side::Bid => {
                self.bids
                    .iter()
                    .rev()  
                    .take(n)
                    .map(|(p, q)| (*p, *q))
                    .collect()
            }
            Side::Ask => {
                self.asks
                    .iter()
                    .take(n)
                    .map(|(p, q)| (*p, *q))
                    .collect()
            }
        }
    }

    fn get_total_quantity(&self, side: Side) -> Quantity {
        match side {
            Side::Bid => self.bids.values().sum(),
            Side::Ask => self.asks.values().sum(),
        }
    }
}