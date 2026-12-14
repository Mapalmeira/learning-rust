/// Something that can introduce itself.
///
/// `describe` has a default implementation built on `name`. Implementors may override it.
pub trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {
        format!("This is {}.", self.name())
    }
}

pub struct Dog;

pub struct Cat {
    pub lives: u8,
}

/// Exercise 2a. A dog is named `"a dog"` and keeps the default description.
impl Describe for Dog {
    fn name(&self) -> String {
        todo!()
    }
}

/// Exercise 2b. A cat is named `"a cat"` and overrides `describe` with `"A cat with <lives> lives."`.
impl Describe for Cat {
    fn name(&self) -> String {
        todo!()
    }

    fn describe(&self) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn describe_generic<T: Describe>(item: &T) -> String {
        item.describe()
    }

    #[test_guard::test]
    fn dog_name() {
        assert_eq!(Dog.name(), "a dog");
    }

    #[test_guard::test]
    fn dog_uses_the_default_description() {
        assert_eq!(Dog.describe(), "This is a dog.");
    }

    #[test_guard::test]
    fn cat_name() {
        assert_eq!(Cat { lives: 9 }.name(), "a cat");
    }

    #[test_guard::test]
    fn cat_overrides_the_description() {
        assert_eq!(Cat { lives: 9 }.describe(), "A cat with 9 lives.");
    }

    #[test_guard::test]
    fn cat_name_does_not_depend_on_its_lives() {
        for lives in [0u8, 1, 9, u8::MAX] {
            assert_eq!(Cat { lives }.name(), "a cat", "lives = {lives}");
        }
    }

    #[test_guard::test]
    fn cat_description_shows_the_number_of_lives() {
        let cases = [
            (0u8, "A cat with 0 lives."),
            (1, "A cat with 1 lives."),
            (7, "A cat with 7 lives."),
            (u8::MAX, "A cat with 255 lives."),
        ];
        for (lives, expected) in cases {
            assert_eq!(Cat { lives }.describe(), expected, "lives = {lives}");
        }
    }

    #[test_guard::test]
    fn descriptions_through_a_generic_function() {
        assert_eq!(describe_generic(&Dog), "This is a dog.");
        assert_eq!(describe_generic(&Cat { lives: 3 }), "A cat with 3 lives.");
    }

    #[test_guard::test]
    fn descriptions_through_trait_objects() {
        let animals: Vec<Box<dyn Describe>> = vec![Box::new(Cat { lives: 2 }), Box::new(Dog)];
        let descriptions: Vec<String> = animals.iter().map(|a| a.describe()).collect();
        assert_eq!(descriptions, vec!["A cat with 2 lives.", "This is a dog."]);
    }
}
