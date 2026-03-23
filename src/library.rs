use std::collections::HashMap;

use crate::book::Book;

#[derive(Debug, Default)]
pub struct Library {
    books: HashMap<Book, (usize, usize)>, // (borrowed_copies, total_copies)
}

impl Library {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_book(&mut self, book: Book) {
        let entry = self.books.entry(book).or_insert((0, 0));
        entry.1 += 1;
    }

    pub fn remove_book(&mut self, title: &str, author: &str) -> Result<(), String> {
        let book = self
            .books
            .keys()
            .find(|book| book.title == title && book.author == author)
            .cloned()
            .ok_or_else(|| "Book not found".to_string())?;

        let (borrowed, total) = self.books.get(&book).copied().unwrap();

        if borrowed == total {
            return Err("Cannot remove book: all copies are borrowed".to_string());
        }

        if total == 1 {
            self.books.remove(&book);
        } else {
            self.books.insert(book, (borrowed, total - 1));
        }

        Ok(())
    }

    pub fn borrow_book(&mut self, title: &str, author: &str) -> Result<(), String> {
        let book = self
            .books
            .keys()
            .find(|book| book.title == title && book.author == author)
            .cloned()
            .ok_or_else(|| "Book not found".to_string())?;

        let (borrowed, total) = self.books.get(&book).copied().unwrap();

        if borrowed == total {
            return Err("No available copies to borrow".to_string());
        }

        self.books.insert(book, (borrowed + 1, total));
        Ok(())
    }

    pub fn return_book(&mut self, title: &str, author: &str) -> Result<(), String> {
        let book = self
            .books
            .keys()
            .find(|book| book.title == title && book.author == author)
            .cloned()
            .ok_or_else(|| "Book not found".to_string())?;

        let (borrowed, total) = self.books.get(&book).copied().unwrap();

        if borrowed == 0 {
            return Err("No borrowed copies to return".to_string());
        }

        self.books.insert(book, (borrowed - 1, total));
        Ok(())
    }

    pub fn print_book_info(&self, title: &str, author: &str) {
        if let Some((book, (borrowed, total))) = self
            .books
            .iter()
            .find(|(book, _)| book.title == title && book.author == author)
        {
            println!("{book}");
            println!("Borrowed copies: {borrowed}");
            println!("Total copies: {total}");
            println!("Available copies: {}", total - borrowed);
        } else {
            println!("Book not found");
        }
    }

    pub fn print_all_books(&self) {
        if self.books.is_empty() {
            println!("Library is empty");
            return;
        }

        for (book, (borrowed, total)) in &self.books {
            println!("{book}");
            println!("Borrowed copies: {borrowed}");
            println!("Total copies: {total}");
            println!("Available copies: {}", total - borrowed);
            println!("--------------------");
        }
    }
}
