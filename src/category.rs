use std::fmt::{Display, Formatter, Result};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Category {
    Horror,
    Science,
    Fantasy,
    History,
    Drama,
    Cooking,
}

impl Display for Category {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let text = match self {
            Category::Horror => "Horror",
            Category::Science => "Science",
            Category::Fantasy => "Fantasy",
            Category::History => "History",
            Category::Drama => "Drama",
            Category::Cooking => "Cooking",
        };

        write!(f, "{text}")
    }
}

impl Category {
    pub fn from_input(input: &str) -> Option<Self> {
        match input.trim().to_lowercase().as_str() {
            "horror" => Some(Category::Horror),
            "science" => Some(Category::Science),
            "fantasy" => Some(Category::Fantasy),
            "history" => Some(Category::History),
            "drama" => Some(Category::Drama),
            "cooking" => Some(Category::Cooking),
            _ => None,
        }
    }
}
