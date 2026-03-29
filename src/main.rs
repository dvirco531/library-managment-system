mod book;
mod category;
mod library;

use std::io;

use book::Book;
use category::Category;
use library::Library;

const ADD_BOOK: u32 = 1;
const REMOVE_BOOK: u32 = 2;
const BORROW_BOOK: u32 = 3;
const RETURN_BOOK: u32 = 4;
const PRINT_BOOK_INFO: u32 = 5;
const PRINT_ALL_BOOKS: u32 = 6;
const EXIT: u32 = 7;

fn read_input(prompt: &str) -> String {
    let mut input = String::new();
    println!("{prompt}");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}

fn read_menu() -> Option<u32> {
    read_input("Choose an option:").parse::<u32>().ok()
}

fn print_menu() {
    println!("\n===== Library Menu =====");
    println!("{ADD_BOOK}. Add new book");
    println!("{REMOVE_BOOK}. Remove book");
    println!("{BORROW_BOOK}. Borrow book");
    println!("{RETURN_BOOK}. Return book");
    println!("{PRINT_BOOK_INFO}. Print book info");
    println!("{PRINT_ALL_BOOKS}. Print all books");
    println!("{EXIT}. Exit");
}

fn handle_add_book(library: &mut Library) {
    let title = read_input("Enter title:");
    let author = read_input("Enter author:");
    let category_input =
        read_input("Enter category (Horror, Science, Fantasy, History, Drama, Cooking):");
    let publish_year_input = read_input("Enter publish year:");

    let category = match Category::from_input(&category_input) {
        Some(category) => category,
        None => {
            println!("Invalid category");
            return;
        }
    };

    let publish_year = match publish_year_input.parse::<u32>() {
        Ok(year) => year,
        Err(_) => {
            println!("Invalid publish year");
            return;
        }
    };

    let book = Book::new(title, author, category, publish_year);
    library.add_book(book);
    println!("Book added successfully");
}

fn handle_remove_book(library: &mut Library) {
    let title = read_input("Enter title:");
    let author = read_input("Enter author:");

    match library.remove_book(&title, &author) {
        Ok(()) => println!("Book removed successfully"),
        Err(error) => println!("{error}"),
    }
}

fn handle_borrow_book(library: &mut Library) {
    let title = read_input("Enter title:");
    let author = read_input("Enter author:");

    match library.borrow_book(&title, &author) {
        Ok(()) => println!("Book borrowed successfully"),
        Err(error) => println!("{error}"),
    }
}

fn handle_return_book(library: &mut Library) {
    let title = read_input("Enter title:");
    let author = read_input("Enter author:");

    match library.return_book(&title, &author) {
        Ok(()) => println!("Book returned successfully"),
        Err(error) => println!("{error}"),
    }
}

fn handle_print_book_info(library: &Library) {
    let title = read_input("Enter title:");
    let author = read_input("Enter author:");
    library.print_book_info(&title, &author);
}

fn handle_print_all_books(library: &Library) {
    library.print_all_books();
}

fn main() {
    let mut library = Library::new();

    loop {
        print_menu();

        match read_menu() {
            Some(ADD_BOOK) => handle_add_book(&mut library),
            Some(REMOVE_BOOK) => handle_remove_book(&mut library),
            Some(BORROW_BOOK) => handle_borrow_book(&mut library),
            Some(RETURN_BOOK) => handle_return_book(&mut library),
            Some(PRINT_BOOK_INFO) => handle_print_book_info(&library),
            Some(PRINT_ALL_BOOKS) => handle_print_all_books(&library),
            Some(EXIT) => {
                println!("Library Closes!");
                break;
            }
            Some(_) | None => println!("Invalid option"),
        }
    }
}
