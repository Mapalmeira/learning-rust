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

    #[test]
    fn dog_name() {
        assert_eq!(Dog.name(), "a dog");
    }

    #[test]
    fn dog_uses_the_default_description() {
        assert_eq!(Dog.describe(), "This is a dog.");
    }

    #[test]
    fn cat_name() {
        assert_eq!(Cat { lives: 9 }.name(), "a cat");
    }

    #[test]
    fn cat_overrides_the_description() {
        assert_eq!(Cat { lives: 9 }.describe(), "A cat with 9 lives.");
    }
}
