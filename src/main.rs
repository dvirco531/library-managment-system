mod book;
mod category;
mod library;

use std::io;

use book::Book;
use category::Category;
use library::Library;

fn read_input(prompt: &str) -> String {
    let mut input = String::new();
    println!("{prompt}");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}

fn main() {
    let mut library = Library::new();

    loop {
        println!("\n===== Library Menu =====");
        println!("1. Add new book");
        println!("2. Remove book");
        println!("3. Borrow book");
        println!("4. Return book");
        println!("5. Print book info");
        println!("6. Print all books");
        println!("7. Exit");

        let choice = read_input("Choose an option:");

        match choice.as_str() {
            "1" => {
                let title = read_input("Enter title:");
                let author = read_input("Enter author:");
                let category_input = read_input(
                    "Enter category (Horror, Science, Fantasy, History, Drama, Cooking):",
                );
                let publish_year_input = read_input("Enter publish year:");

                let category = match Category::from_input(&category_input) {
                    Some(category) => category,
                    None => {
                        println!("Invalid category");
                        continue;
                    }
                };

                let publish_year = match publish_year_input.parse::<u32>() {
                    Ok(year) => year,
                    Err(_) => {
                        println!("Invalid publish year");
                        continue;
                    }
                };

                let book = Book::new(title, author, category, publish_year);
                library.add_book(book);
                println!("Book added successfully");
            }
            "2" => {
                let title = read_input("Enter title:");
                let author = read_input("Enter author:");

                match library.remove_book(&title, &author) {
                    Ok(()) => println!("Book removed successfully"),
                    Err(error) => println!("{error}"),
                }
            }
            "3" => {
                let title = read_input("Enter title:");
                let author = read_input("Enter author:");

                match library.borrow_book(&title, &author) {
                    Ok(()) => println!("Book borrowed successfully"),
                    Err(error) => println!("{error}"),
                }
            }
            "4" => {
                let title = read_input("Enter title:");
                let author = read_input("Enter author:");

                match library.return_book(&title, &author) {
                    Ok(()) => println!("Book returned successfully"),
                    Err(error) => println!("{error}"),
                }
            }
            "5" => {
                let title = read_input("Enter title:");
                let author = read_input("Enter author:");
                library.print_book_info(&title, &author);
            }
            "6" => {
                library.print_all_books();
            }
            "7" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option"),
        }
    }
}
