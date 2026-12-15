export type UserId = number;
export type AssetId = number;
export type MarketId = number;
export type OrderId = number;
export type TradeId = number;
export type Sequence = number;

export type Amount = string;

export type Price = string;
export type Quantity = string;

export type Side = "Buy" | "Sell";

export type OrderStatus =
  | "Open"
  | "PartiallyFilled"
  | "Filled"
  | "Cancelled";

export type RejectReason =
  | "UnknownMarket"
  | "InvalidPrice"
  | "InvalidQuantity"
  | "BelowMinNotional"
  | "ZeroAmount"
  | "InsufficientBalance"
  | "OrderNotFound"
  | "NotOrderOwner"
  | "Overflow"
  | "UnknownUser"
  | "UnknownAsset";

export interface BalanceDeposited {
  user_id: UserId;
  asset_id: AssetId;
  amount: Amount;
}

export interface BalanceWithdrawn {
  user_id: UserId;
  asset_id: AssetId;
  amount: Amount;
}

export interface FundsLocked {
  user_id: UserId;
  asset_id: AssetId;
  amount: Amount;
  order_id: OrderId;
}

export interface FundsUnlocked {
  user_id: UserId;
  asset_id: AssetId;
  amount: Amount;
  order_id: OrderId;
}

export interface LockedTransferred {
  from_user: UserId;
  to_user: UserId;
  asset_id: AssetId;
  amount: Amount;
}

export interface OrderPlaced {
  order_id: OrderId;
  user_id: UserId;
  market_id: MarketId;
  side: Side;
  price: Price;
  qty: Quantity;
}

export interface Trade {
  trade_id: TradeId;
  market_id: MarketId;
  price: Price;
  qty: Quantity;
  maker_order: OrderId;
  maker_user: UserId;
  taker_order: OrderId;
  taker_user: UserId;
  taker_side: Side;
}

export interface OrderUpdated {
  order_id: OrderId;
  user_id: UserId;
  market_id: MarketId;
  status: OrderStatus;
  remaining: Quantity;
}

export interface OrderCancelled {
  order_id: OrderId;
  user_id: UserId;
  market_id: MarketId;
  remaining: Quantity;
}

export interface Rejected {
  user_id: UserId;
  reason: RejectReason;
}

export type Event =
  | { BalanceDeposited: BalanceDeposited }
  | { BalanceWithdrawn: BalanceWithdrawn }
  | { FundsLocked: FundsLocked }
  | { FundsUnlocked: FundsUnlocked }
  | { LockedTransferred: LockedTransferred }
  | { OrderPlaced: OrderPlaced }
  | { Trade: Trade }
  | { OrderUpdated: OrderUpdated }
  | { OrderCancelled: OrderCancelled }
  | { Rejected: Rejected };


  export interface SequencedEvent {
  seq: Sequence;
  event: Event;
}
