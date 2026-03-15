use std::collections::HashMap;

use bevy::prelude::*;

use crate::types::Item;

/// Attached to any entity that stores items (buildings, warehouses).
#[derive(Debug, Clone, Component, Default)]
pub struct Inventory {
    /// Current stock per item type.
    pub stock: HashMap<Item, u32>,
    /// Hard cap per item type (set by building definition).
    pub capacity: HashMap<Item, u32>,
    /// Reserved stock: claimed by a job but not yet picked up.
    /// available = stock[item] - reserved[item]
    pub reserved: HashMap<Item, u32>,
}

impl Inventory {
    pub fn new(capacity: HashMap<Item, u32>) -> Self {
        Self {
            stock: HashMap::new(),
            capacity,
            reserved: HashMap::new(),
        }
    }

    /// Unreserved stock available for pickup or consumption.
    pub fn available(&self, item: Item) -> u32 {
        let stock = self.stock.get(&item).copied().unwrap_or(0);
        let reserved = self.reserved.get(&item).copied().unwrap_or(0);
        stock.saturating_sub(reserved)
    }

    /// True if this item's slot is at or above capacity.
    pub fn is_full(&self, item: Item) -> bool {
        let stock = self.stock.get(&item).copied().unwrap_or(0);
        let cap = self.capacity.get(&item).copied().unwrap_or(0);
        stock >= cap
    }

    /// Add items, clamped to capacity. Returns amount actually added.
    pub fn add(&mut self, item: Item, amount: u32) -> u32 {
        let stock = self.stock.entry(item).or_insert(0);
        let cap = self.capacity.get(&item).copied().unwrap_or(0);
        let space = cap.saturating_sub(*stock);
        let added = amount.min(space);
        *stock += added;
        added
    }

    /// Remove items. Returns amount actually removed.
    pub fn remove(&mut self, item: Item, amount: u32) -> u32 {
        let stock = self.stock.entry(item).or_insert(0);
        let removed = amount.min(*stock);
        *stock -= removed;
        removed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_inv() -> Inventory {
        let mut caps = HashMap::new();
        caps.insert(Item::Grain, 20);
        Inventory::new(caps)
    }

    #[test]
    fn available_returns_unreserved() {
        let mut inv = make_inv();
        inv.stock.insert(Item::Grain, 10);
        inv.reserved.insert(Item::Grain, 3);
        assert_eq!(inv.available(Item::Grain), 7);
    }

    #[test]
    fn available_clamps_to_zero() {
        let mut inv = make_inv();
        inv.stock.insert(Item::Grain, 2);
        inv.reserved.insert(Item::Grain, 5);
        assert_eq!(inv.available(Item::Grain), 0);
    }

    #[test]
    fn is_full() {
        let mut inv = make_inv();
        assert!(!inv.is_full(Item::Grain));
        inv.stock.insert(Item::Grain, 20);
        assert!(inv.is_full(Item::Grain));
    }

    #[test]
    fn add_respects_capacity() {
        let mut inv = make_inv();
        let added = inv.add(Item::Grain, 25);
        assert_eq!(added, 20);
        assert_eq!(inv.stock[&Item::Grain], 20);
    }
}
