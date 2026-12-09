use std::{collections::BTreeMap, vec};

use crate::{
    balance::{
        BalanceError::{self},
        Balances,
    },
    book::OrderBooks,
    command::{Cancel, Command, Deposit, PlaceLimit, Withdraw},
    engine::Engine,
    event::{
        self, BalanceDeposited, BalanceWithdrawn,
        Event::{self},
        OrderPlaced, RejectReason, Rejected, Sequence, SequencedEvent,
    },
    market::{Asset, Market},
    order::Order,
    types::{Amount, AssetId, OrderId, OrderStatus, Price, Quantity, Side, UserId},
};

const FEE_USER: UserId = UserId(0);
const MAKER_FEE_BPS: u128 = 10;
const TAKER_FEE_BPS: u128 = 20;

impl Engine {
    pub fn new(markets: Vec<Market>, assets: Vec<Asset>) -> Self {
        let market_map: BTreeMap<crate::types::MarketId, Market> = markets
            .into_iter()
            .map(|market| (market.id, market))
            .collect::<BTreeMap<_, _>>();

        let asset_map = assets
            .into_iter()
            .map(|asset| (asset.id, asset))
            .collect::<BTreeMap<_, _>>();

        let orderbooks = OrderBooks::new(market_map.keys().copied());

        Self {
            orderbooks,
            balances: Balances::default(),
            markets: market_map,
            assets: asset_map,
            order_id_counter: 1,
            trade_id_counter: 1,
            event_sequence_counter: 1,
        }
    }

    pub fn apply(&mut self, command: Command) -> Vec<SequencedEvent> {
        match command {
            Command::Deposit(_cmd) => self.deposit(_cmd),
            Command::Withdraw(_cmd) => self.withdraw(_cmd),
            Command::PlaceLimit(_cmd) => self.place_limit(_cmd),
            Command::Cancel(_cmd) => self.cancel(_cmd),
        }
    }

    fn emit(&mut self, event: Event) -> SequencedEvent {
        let seq = Sequence(self.event_sequence_counter);
        self.event_sequence_counter += 1;
        SequencedEvent { seq, event }
    }

    fn reject(&mut self, user_id: UserId, reason: RejectReason) -> Vec<SequencedEvent> {
        let event = Event::Rejected(Rejected { user_id, reason });
        vec![self.emit(event)]
    }

    fn quote_value(&self, market: &Market, price: Price, qty: Quantity) -> Option<u128> {
        let base_asset = self.assets.get(&market.base_asset)?;
        let divisor = 10u128.checked_pow(base_asset.decimals as u32)?;
        (price.0 as u128)
            .checked_mul(qty.0 as u128)?
            .checked_div(divisor)
    }

    fn settle_leg(
        &mut self,
        payer: UserId,
        receiver: UserId,
        asset: AssetId,
        amount: Amount,
        fee: u128,
    ) -> Vec<Event> {
        let mut out = Vec::new();

        if fee > 0 {
            self.balances
                .transfer_locked(payer, FEE_USER, asset, fee)
                .expect("payer has this locked");
            out.push(Event::LockedTransferred(event::LockedTransferred {
                from_user: payer,
                to_user: FEE_USER,
                asset_id: asset,
                amount: fee,
            }));
        }

        let net = amount - fee;

        if net > 0 {
            self.balances
                .transfer_locked(payer, receiver, asset, net)
                .expect("payer has this locked");
            out.push(Event::LockedTransferred(event::LockedTransferred {
                from_user: payer,
                to_user: receiver,
                asset_id: asset,
                amount: net,
            }));
        }
        out
    }

    fn deposit(&mut self, _cmd: Deposit) -> Vec<SequencedEvent> {
        if _cmd.amount == 0 {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::ZeroAmount,
            });
            return vec![self.emit(event)];
        }

        if _cmd.user_id == UserId(0) {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::UnknownUser,
            });
            return vec![self.emit(event)];
        }

        if !self.assets.contains_key(&_cmd.asset_id) {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::UnknownAsset,
            });
            return vec![self.emit(event)];
        }

        let result = self
            .balances
            .deposit(_cmd.user_id, _cmd.asset_id, _cmd.amount);

        match result {
            Ok(()) => {
                let event = Event::BalanceDeposited(BalanceDeposited {
                    user_id: _cmd.user_id,
                    asset_id: _cmd.asset_id,
                    amount: _cmd.amount,
                });

                return vec![self.emit(event)];
            }

            Err(BalanceError::Overflow) => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::Overflow,
                });

                return vec![self.emit(event)];
            }
            Err(BalanceError::InvalidAmount) => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::ZeroAmount,
                });

                return vec![self.emit(event)];
            }
            Err(BalanceError::Insufficient) => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::InsufficientBalance,
                });

                return vec![self.emit(event)];
            }
        }
    }

    fn withdraw(&mut self, _cmd: Withdraw) -> Vec<SequencedEvent> {
        if _cmd.amount == 0 {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::ZeroAmount,
            });
            return vec![self.emit(event)];
        }

        if !self.assets.contains_key(&_cmd.asset_id) {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::UnknownAsset,
            });
            return vec![self.emit(event)];
        }

        let result = self
            .balances
            .withdraw(_cmd.user_id, _cmd.asset_id, _cmd.amount);

        match result {
            Ok(()) => {
                let event = Event::BalanceWithdrawn(BalanceWithdrawn {
                    user_id: _cmd.user_id,
                    asset_id: _cmd.asset_id,
                    amount: _cmd.amount,
                });
                return vec![self.emit(event)];
            }
            Err(BalanceError::Overflow) => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::Overflow,
                });
                return vec![self.emit(event)];
            }
            Err(BalanceError::Insufficient) => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::InsufficientBalance,
                });
                return vec![self.emit(event)];
            }
            Err(BalanceError::InvalidAmount) => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::ZeroAmount,
                });
                return vec![self.emit(event)];
            }
        }
    }

    fn place_limit(&mut self, _cmd: PlaceLimit) -> Vec<SequencedEvent> {
        if !self.markets.contains_key(&_cmd.market_id) {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::UnknownMarket,
            });
            return vec![self.emit(event)];
        }

        if _cmd.price == Price(0) {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::InvalidPrice,
            });

            return vec![self.emit(event)];
        }

        if _cmd.quantity == Quantity(0) {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::InvalidQuantity,
            });

            return vec![self.emit(event)];
        }

        let market = self.markets.get(&_cmd.market_id).unwrap().clone();

        if _cmd.price.0 % market.tick_size.0 != 0 {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::InvalidPrice,
            });
            return vec![self.emit(event)];
        }

        if _cmd.quantity.0 % market.lot_size.0 != 0 {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::InvalidQuantity,
            });
            return vec![self.emit(event)];
        }

        if _cmd.quantity.0 < market.min_qty.0 {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::InvalidQuantity,
            });
            return vec![self.emit(event)];
        }

        let base_asset = self.assets.get(&market.base_asset).unwrap();

        let notional = (_cmd.price.0 as u128)
            .checked_mul(_cmd.quantity.0 as u128)
            .and_then(|value| {
                10u128
                    .checked_pow(base_asset.decimals as u32)
                    .and_then(|divisor| value.checked_div(divisor))
            });

        let Some(notional) = notional else {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::Overflow,
            });
            return vec![self.emit(event)];
        };

        if notional < market.min_notional as u128 {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::BelowMinNotional,
            });
            return vec![self.emit(event)];
        }

        let (lock_asset, lock_amount) = match _cmd.side {
            Side::Buy => (market.quote_asset, notional),
            Side::Sell => (market.base_asset, _cmd.quantity.0 as u128),
        };

        match self.balances.lock(_cmd.user_id, lock_asset, lock_amount) {
            Ok(()) => {}
            Err(BalanceError::Overflow) => {
                return self.reject(_cmd.user_id, RejectReason::Overflow);
            }
            Err(BalanceError::Insufficient) => {
                return self.reject(_cmd.user_id, RejectReason::InsufficientBalance);
            }
            Err(BalanceError::InvalidAmount) => {
                return self.reject(_cmd.user_id, RejectReason::ZeroAmount);
            }
        }

        let order_id = OrderId(self.order_id_counter);
        self.order_id_counter += 1;

        let order = Order {
            id: order_id,
            user_id: _cmd.user_id,
            side: _cmd.side,
            price: _cmd.price,
            qty: _cmd.quantity,
            remaining: _cmd.quantity,
        };

        let mut events = Vec::new();

        let placed = Event::OrderPlaced(OrderPlaced {
            order_id,
            user_id: _cmd.user_id,
            market_id: _cmd.market_id,
            side: _cmd.side,
            price: _cmd.price,
            qty: _cmd.quantity,
        });
        events.push(self.emit(placed));

        let locked = Event::FundsLocked(event::FundsLocked {
            user_id: _cmd.user_id,
            asset_id: lock_asset,
            amount: lock_amount,
            order_id,
        });
        events.push(self.emit(locked));

        let other_side = match _cmd.side {
            Side::Buy => Side::Sell,
            Side::Sell => Side::Buy,
        };

        let mut remaining = _cmd.quantity;
        let mut filled_something = false;
        let mut self_trade = false;

        while remaining.0 > 0 {
            let resting = match self
                .orderbooks
                .get_mut(_cmd.market_id)
                .expect("a book exists for every market")
                .best_order_on(other_side)
            {
                Some(order) => order,
                None => break,
            };

            let crosses = match _cmd.side {
                Side::Buy => resting.price.0 <= _cmd.price.0,
                Side::Sell => resting.price.0 >= _cmd.price.0,
            };

            if !crosses {
                break;
            }

            if resting.user_id == _cmd.user_id {
                self_trade = true;
                break;
            }

            let fill_qty = if remaining.0 < resting.remaining.0 {
                remaining
            } else {
                resting.remaining
            };
            let trade_price = resting.price;

            let (buyer, seller) = match _cmd.side {
                Side::Buy => (_cmd.user_id, resting.user_id),
                Side::Sell => (resting.user_id, _cmd.user_id),
            };

            let quote_amount = self
                .quote_value(&market, trade_price, fill_qty)
                .expect("this value was already checked when the orders were placed");
            let base_amount = fill_qty.0 as u128;

            //here
            let taker_is_buyer = matches!(_cmd.side, Side::Buy);

            let (buyer_bps, seller_bps) = if taker_is_buyer {
                (TAKER_FEE_BPS, MAKER_FEE_BPS)
            } else {
                (MAKER_FEE_BPS, TAKER_FEE_BPS)
            };

            let quote_fee = quote_amount.checked_mul(seller_bps).expect("fee math") / 10_000;
            let base_fee = quote_amount.checked_mul(buyer_bps).expect("fee math") / 10_000;

            let quote_moves =
                self.settle_leg(buyer, seller, market.quote_asset, quote_amount, quote_fee);

            let base_moves =
                self.settle_leg(seller, buyer, market.base_asset, base_amount, base_fee);

            // self.balances
            //     .transfer_locked(buyer, seller, market.quote_asset, quote_amount)
            //     .expect("buyer has the quote asset locked");
            // self.balances
            //     .transfer_locked(seller, buyer, market.base_asset, base_amount)
            //     .expect("seller has the base asset locked");

            let mut refund: u128 = 0;
            if matches!(_cmd.side, Side::Buy) && trade_price.0 < _cmd.price.0 {
                let value_at_limit = self
                    .quote_value(&market, _cmd.price, fill_qty)
                    .expect("this value was already checked when the order was placed");
                refund = value_at_limit.saturating_sub(quote_amount);
                if refund > 0 {
                    self.balances
                        .unlock(_cmd.user_id, market.quote_asset, refund)
                        .expect("buyer has this much locked");
                }
            }

            let book = self
                .orderbooks
                .get_mut(_cmd.market_id)
                .expect("a book exists for every market");
            let (resting_status, resting_left) = if fill_qty.0 == resting.remaining.0 {
                book.cancel(resting.id)
                    .expect("the resting order is in the book");
                (OrderStatus::Filled, Quantity(0))
            } else {
                book.reduce(resting.id, fill_qty)
                    .expect("the resting order is in the book");
                (
                    OrderStatus::PartiallyFilled,
                    Quantity(resting.remaining.0 - fill_qty.0),
                )
            };

            remaining = Quantity(remaining.0 - fill_qty.0);
            filled_something = true;

            let trade_id = event::TradeId(self.trade_id_counter);
            self.trade_id_counter += 1;

            let trade = Event::Trade(event::Trade {
                trade_id,
                market_id: _cmd.market_id,
                price: trade_price,
                qty: fill_qty,
                maker_order: resting.id,
                maker_user: resting.user_id,
                taker_order: order_id,
                taker_user: _cmd.user_id,
                taker_side: _cmd.side,
            });
            events.push(self.emit(trade));

            for ev in quote_moves {
                events.push(self.emit(ev));
            }

            for ev in base_moves {
                events.push(self.emit(ev));
            }

            // let quote_moved = Event::LockedTransferred(event::LockedTransferred {
            //     from_user: buyer,
            //     to_user: seller,
            //     asset_id: market.quote_asset,
            //     amount: quote_amount,
            // });
            // events.push(self.emit(quote_moved));

            // let base_moved = Event::LockedTransferred(event::LockedTransferred {
            //     from_user: seller,
            //     to_user: buyer,
            //     asset_id: market.base_asset,
            //     amount: base_amount,
            // });
            // events.push(self.emit(base_moved));

            if refund > 0 {
                let unlocked = Event::FundsUnlocked(event::FundsUnlocked {
                    user_id: _cmd.user_id,
                    asset_id: market.quote_asset,
                    amount: refund,
                    order_id,
                });
                events.push(self.emit(unlocked));
            }

            let resting_updated = Event::OrderUpdated(event::OrderUpdated {
                order_id: resting.id,
                user_id: resting.user_id,
                market_id: _cmd.market_id,
                status: resting_status,
                remaining: resting_left,
            });
            events.push(self.emit(resting_updated));
        }

        if filled_something {
            let our_status = if remaining.0 == 0 {
                OrderStatus::Filled
            } else {
                OrderStatus::PartiallyFilled
            };
            let our_update = Event::OrderUpdated(event::OrderUpdated {
                order_id,
                user_id: _cmd.user_id,
                market_id: _cmd.market_id,
                status: our_status,
                remaining,
            });
            events.push(self.emit(our_update));
        }

        if remaining.0 > 0 {
            if self_trade {
                let (unlock_asset, unlock_amount) = match _cmd.side {
                    Side::Buy => (
                        market.quote_asset,
                        self.quote_value(&market, _cmd.price, remaining)
                            .expect("this value was already checked when the order was placed"),
                    ),
                    Side::Sell => (market.base_asset, remaining.0 as u128),
                };

                if unlock_amount > 0 {
                    self.balances
                        .unlock(_cmd.user_id, unlock_asset, unlock_amount)
                        .expect("this much is still locked for the order");
                }

                let cancelled = Event::OrderCancelled(event::OrderCancelled {
                    user_id: _cmd.user_id,
                    order_id,
                    market_id: _cmd.market_id,
                    remaining,
                });
                events.push(self.emit(cancelled));

                if unlock_amount > 0 {
                    let unlocked = Event::FundsUnlocked(event::FundsUnlocked {
                        user_id: _cmd.user_id,
                        asset_id: unlock_asset,
                        amount: unlock_amount,
                        order_id,
                    });
                    events.push(self.emit(unlocked));
                }
            } else {
                let mut resting_order = order;
                resting_order.remaining = remaining;

                self.orderbooks
                    .get_mut(_cmd.market_id)
                    .expect("a book exists for every market")
                    .insert(resting_order)
                    .expect("a freshly placed order is valid");
            }
        }

        events
    }

    fn cancel(&mut self, _cmd: Cancel) -> Vec<SequencedEvent> {
        if !self.markets.contains_key(&_cmd.market_id) {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::UnknownMarket,
            });
            return vec![self.emit(event)];
        }
        let market = self.markets.get(&_cmd.market_id).unwrap().clone();

        let book = match self.orderbooks.get_mut(_cmd.market_id) {
            Some(book) => book,
            None => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::OrderNotFound,
                });
                return vec![self.emit(event)];
            }
        };

        let order = match book.get(_cmd.order_id) {
            Some(order) => order,
            None => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::OrderNotFound,
                });
                return vec![self.emit(event)];
            }
        };

        if order.user_id != _cmd.user_id {
            let event = Event::Rejected(Rejected {
                user_id: _cmd.user_id,
                reason: RejectReason::NotOrderOwner,
            });
            return vec![self.emit(event)];
        }

        let side = order.side;
        let price = order.price;
        let remaining = order.remaining;

        let (asset_id, refund) = match side {
            Side::Buy => {
                let base_asset = self.assets.get(&market.base_asset).unwrap();

                let refund = (price.0 as u128)
                    .checked_mul(remaining.0 as u128)
                    .and_then(|value| {
                        10u128
                            .checked_pow(base_asset.decimals as u32)
                            .and_then(|divisor| value.checked_div(divisor))
                    });

                let refund = match refund {
                    Some(value) => value,
                    None => {
                        let event = Event::Rejected(Rejected {
                            user_id: _cmd.user_id,
                            reason: RejectReason::Overflow,
                        });
                        return vec![self.emit(event)];
                    }
                };

                (market.quote_asset, refund)
            }

            Side::Sell => (market.base_asset, remaining.0 as u128),
        };

        if refund > 0 {
            match self.balances.unlock(_cmd.user_id, asset_id, refund) {
                Ok(()) => {}
                Err(BalanceError::Overflow) => {
                    return self.reject(_cmd.user_id, RejectReason::Overflow);
                }
                Err(BalanceError::Insufficient) => {
                    return self.reject(_cmd.user_id, RejectReason::InsufficientBalance);
                }
                Err(BalanceError::InvalidAmount) => {
                    return self.reject(_cmd.user_id, RejectReason::ZeroAmount);
                }
            }
        }

        let removed_order = match book.cancel(_cmd.order_id) {
            Ok(order) => order,
            Err(_) => {
                let event = Event::Rejected(Rejected {
                    user_id: _cmd.user_id,
                    reason: RejectReason::OrderNotFound,
                });
                return vec![self.emit(event)];
            }
        };

        let cancelled = Event::OrderCancelled(event::OrderCancelled {
            user_id: _cmd.user_id,
            order_id: _cmd.order_id,
            market_id: _cmd.market_id,
            remaining: removed_order.remaining,
        });

        let unlocked = Event::FundsUnlocked(event::FundsUnlocked {
            user_id: _cmd.user_id,
            asset_id,
            amount: refund,
            order_id: _cmd.order_id,
        });

        let mut events = vec![self.emit(cancelled)];
        if refund > 0 {
            events.push(self.emit(unlocked));
        }
        events
    }
}
