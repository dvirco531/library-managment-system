use std::fmt::{Display, Formatter, Result};

use crate::category::Category;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub category: Category,
    pub publish_year: u32,
}

impl Book {
    pub fn new(title: String, author: String, category: Category, publish_year: u32) -> Self {
        Self {
            title,
            author,
            category,
            publish_year,
        }
    }
}

impl Display for Book {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f,
            "Title: {}\nAuthor: {}\nCategory: {}\nPublish year: {}",
            self.title, self.author, self.category, self.publish_year
        )
    }
}
