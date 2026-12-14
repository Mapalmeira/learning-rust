use std::collections::BTreeMap;
use std::fmt;

/// Why an inventory operation was refused.
#[derive(Debug, PartialEq)]
pub enum InventoryError {
    /// The item is not in stock at all. It holds the item name.
    UnknownItem(String),
    /// Fewer units are in stock than requested.
    NotEnough {
        item: String,
        available: u32,
        requested: u32,
    },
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
    /// Exercise 8b. Adds `quantity` units of `item`. Quantities never overflow a `u32`.
    pub fn add(&mut self, item: &str, quantity: u32) {
        todo!()
    }

    /// Exercise 8c. Takes `quantity` units of `item` out and returns how many are left.
    ///
    /// An item whose count reaches 0 is removed from the inventory. A refused operation changes nothing.
    pub fn remove(&mut self, item: &str, quantity: u32) -> Result<u32, InventoryError> {
        todo!()
    }

    /// Exercise 8d. Returns a report with one `<item>: <count>` line per item, alphabetically, joined with newlines.
    /// Items are ordered as plain text, so an uppercase letter sorts before a lowercase one.
    pub fn report(&self) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn add_and_report() {
        let mut inventory = Inventory::default();
        inventory.add("pear", 2);
        inventory.add("apple", 3);
        inventory.add("pear", 1);
        assert_eq!(inventory.report(), "apple: 3\npear: 3");
    }

    #[test_guard::test]
    fn remove_returns_what_is_left() {
        let mut inventory = Inventory::default();
        inventory.add("apple", 3);
        assert_eq!(inventory.remove("apple", 2), Ok(1));
    }

    #[test_guard::test]
    fn empty_items_disappear() {
        let mut inventory = Inventory::default();
        inventory.add("apple", 1);
        inventory.remove("apple", 1).unwrap();
        assert_eq!(inventory.report(), "");
    }

    #[test_guard::test]
    fn unknown_item_is_refused() {
        let error = Inventory::default().remove("kiwi", 1).unwrap_err();
        assert_eq!(error.to_string(), "unknown item 'kiwi'");
    }

    #[test_guard::test]
    fn not_enough_is_refused_and_changes_nothing() {
        let mut inventory = Inventory::default();
        inventory.add("apple", 2);
        let error = inventory.remove("apple", 5).unwrap_err();
        assert_eq!(
            (error.to_string(), inventory.report()),
            (
                "only 2 apple left, 5 requested".to_string(),
                "apple: 2".to_string()
            )
        );
    }

    fn stocked(items: &[(&str, u32)]) -> Inventory {
        let mut inventory = Inventory::default();
        for (item, quantity) in items {
            inventory.add(item, *quantity);
        }
        inventory
    }

    #[test_guard::test]
    fn report_of_an_empty_inventory_is_empty() {
        assert_eq!(Inventory::default().report(), "");
    }

    #[test_guard::test]
    fn report_of_one_item_has_no_newline() {
        assert_eq!(stocked(&[("apple", 3)]).report(), "apple: 3");
    }

    #[test_guard::test]
    fn report_is_alphabetical_whatever_the_insertion_order() {
        let inventory = stocked(&[("pear", 1), ("fig", 2), ("apple", 3), ("kiwi", 4)]);
        assert_eq!(inventory.report(), "apple: 3\nfig: 2\nkiwi: 4\npear: 1");
    }

    #[test_guard::test]
    fn report_keeps_non_ascii_names() {
        assert_eq!(stocked(&[("café", 2)]).report(), "café: 2");
    }

    #[test_guard::test]
    fn counts_may_be_large() {
        let mut inventory = stocked(&[("bolt", u32::MAX - 1)]);
        inventory.add("bolt", 1);
        assert_eq!(inventory.remove("bolt", 1), Ok(u32::MAX - 1));
        assert_eq!(inventory.report(), format!("bolt: {}", u32::MAX - 1));
    }

    #[test_guard::test]
    fn removing_everything_answers_zero_and_forgets_the_item() {
        let mut inventory = stocked(&[("apple", 2), ("pear", 1)]);
        assert_eq!(inventory.remove("apple", 2), Ok(0));
        assert_eq!(inventory.report(), "pear: 1");
    }

    #[test_guard::test]
    fn an_emptied_item_is_unknown_afterwards() {
        let mut inventory = stocked(&[("apple", 1)]);
        inventory.remove("apple", 1).unwrap();
        assert_eq!(
            inventory.remove("apple", 1),
            Err(InventoryError::UnknownItem("apple".to_string()))
        );
    }

    #[test_guard::test]
    fn an_emptied_item_can_be_added_again() {
        let mut inventory = stocked(&[("apple", 1)]);
        inventory.remove("apple", 1).unwrap();
        inventory.add("apple", 4);
        assert_eq!(inventory.report(), "apple: 4");
    }

    #[test_guard::test]
    fn removing_one_more_than_available_is_refused() {
        let mut inventory = stocked(&[("apple", 3)]);
        assert_eq!(
            inventory.remove("apple", 4),
            Err(InventoryError::NotEnough {
                item: "apple".to_string(),
                available: 3,
                requested: 4
            })
        );
        assert_eq!(inventory.report(), "apple: 3");
    }

    #[test_guard::test]
    fn removing_from_one_item_keeps_the_others() {
        let mut inventory = stocked(&[("apple", 3), ("pear", 5)]);
        assert_eq!(inventory.remove("pear", 2), Ok(3));
        assert_eq!(inventory.report(), "apple: 3\npear: 3");
    }

    #[test_guard::test]
    fn successive_removals_use_the_remaining_count() {
        let mut inventory = stocked(&[("apple", 5)]);
        assert_eq!(
            (inventory.remove("apple", 2), inventory.remove("apple", 2)),
            (Ok(3), Ok(1))
        );
        assert_eq!(
            inventory.remove("apple", 2),
            Err(InventoryError::NotEnough {
                item: "apple".to_string(),
                available: 1,
                requested: 2
            })
        );
    }

    #[test_guard::test]
    fn unknown_item_leaves_the_stock_unchanged() {
        let mut inventory = stocked(&[("apple", 3)]);
        assert_eq!(
            inventory.remove("kiwi", 1),
            Err(InventoryError::UnknownItem("kiwi".to_string()))
        );
        assert_eq!(inventory.report(), "apple: 3");
    }

    #[test_guard::test]
    fn item_names_are_case_sensitive() {
        let inventory = stocked(&[("Apple", 1), ("apple", 2)]);
        assert_eq!(
            Inventory::default().remove("Apple", 1),
            Err(InventoryError::UnknownItem("Apple".to_string()))
        );
        assert_eq!(inventory.report().lines().count(), 2);
    }

    #[test_guard::test]
    fn display_not_enough_names_item_available_and_requested() {
        let error = InventoryError::NotEnough {
            item: "nut".to_string(),
            available: 0,
            requested: 7,
        };
        assert_eq!(error.to_string(), "only 0 nut left, 7 requested");
    }

    #[test_guard::test]
    fn display_unknown_item_with_unicode() {
        assert_eq!(
            InventoryError::UnknownItem("café".to_string()).to_string(),
            "unknown item 'café'"
        );
    }

    #[test_guard::test]
    fn report_orders_items_as_plain_text() {
        let inventory = stocked(&[("apple", 1), ("Zebra", 2), ("Banana", 3), ("cherry", 4)]);
        assert_eq!(
            inventory.report(),
            "Banana: 3\nZebra: 2\napple: 1\ncherry: 4"
        );
    }
}
