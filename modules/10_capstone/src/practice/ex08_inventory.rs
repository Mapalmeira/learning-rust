use std::collections::BTreeMap;
use std::fmt;

/// Why an inventory operation was refused.
#[derive(Debug, PartialEq)]
pub enum InventoryError {
    /// The item is not in stock at all. It holds the item name.
    UnknownItem(String),
    /// Fewer units are in stock than requested.
    NotEnough { item: String, available: u32, requested: u32 },
}

/// Exercise 8a. Prints `unknown item '<item>'` or `only <available> <item> left, <requested> requested`.
impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Stock counts by item name, kept in alphabetical order.
#[derive(Debug, Default)]
pub struct Inventory {
    stock: BTreeMap<String, u32>,
}

impl Inventory {
    /// Exercise 8b. Adds `quantity` units of `item`.
    pub fn add(&mut self, item: &str, quantity: u32) {
        todo!()
    }

    /// Exercise 8c. Takes `quantity` units of `item` out and returns how many are left.
    ///
    /// An item whose count reaches 0 is removed from the inventory. A refused operation changes nothing.
    /// Review of modules 4 and 5: `get_mut` gives a mutable reference into the map, or `None`.
    pub fn remove(&mut self, item: &str, quantity: u32) -> Result<u32, InventoryError> {
        todo!()
    }

    /// Exercise 8d. Returns a report with one `<item>: <count>` line per item, alphabetically, joined with newlines.
    pub fn report(&self) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_report() {
        let mut inventory = Inventory::default();
        inventory.add("pear", 2);
        inventory.add("apple", 3);
        inventory.add("pear", 1);
        assert_eq!(inventory.report(), "apple: 3\npear: 3");
    }

    #[test]
    fn remove_returns_what_is_left() {
        let mut inventory = Inventory::default();
        inventory.add("apple", 3);
        assert_eq!(inventory.remove("apple", 2), Ok(1));
    }

    #[test]
    fn empty_items_disappear() {
        let mut inventory = Inventory::default();
        inventory.add("apple", 1);
        inventory.remove("apple", 1).unwrap();
        assert_eq!(inventory.report(), "");
    }

    #[test]
    fn unknown_item_is_refused() {
        let error = Inventory::default().remove("kiwi", 1).unwrap_err();
        assert_eq!(error.to_string(), "unknown item 'kiwi'");
    }

    #[test]
    fn not_enough_is_refused_and_changes_nothing() {
        let mut inventory = Inventory::default();
        inventory.add("apple", 2);
        let error = inventory.remove("apple", 5).unwrap_err();
        assert_eq!(
            (error.to_string(), inventory.report()),
            ("only 2 apple left, 5 requested".to_string(), "apple: 2".to_string())
        );
    }
}
