use std::io;

pub fn game() {
    let mut board = [' '; 9];
    let mut current_player = 'X';
    let mut moves = 0;

    println!("Welcome to Tic Tac Toe!");
    println!("Positions are numbered 1-9 as follows:");
    print_board_template();

    loop {
        print_board(&board);
        println!("\nPlayer {}'s turn", current_player);
        println!("Enter position (1-9):");

        let position = get_player_input();

        if position < 1 || position > 9 {
            println!("Invalid position! Please enter a number between 1 and 9.");
            continue;
        }

        let index = position - 1;

        if board[index] != ' ' {
            println!("That position is already taken! Try again.");
            continue;
        }

        board[index] = current_player;
        moves += 1;

        if check_winner(&board, current_player) {
            print_board(&board);
            println!("\n🎉 Player {} wins! 🎉", current_player);
            break;
        }

        if moves == 9 {
            print_board(&board);
            println!("\n🤝 It's a draw! 🤝");
            break;
        }

        current_player = if current_player == 'X' { 'O' } else { 'X' };
    }
}

fn print_board(board: &[char; 9]) {
    println!("\n     |     |     ");
    println!("  {}  |  {}  |  {}  ", board[0], board[1], board[2]);
    println!("_____|_____|_____");
    println!("     |     |     ");
    println!("  {}  |  {}  |  {}  ", board[3], board[4], board[5]);
    println!("_____|_____|_____");
    println!("     |     |     ");
    println!("  {}  |  {}  |  {}  ", board[6], board[7], board[8]);
    println!("     |     |     ");
}

fn print_board_template() {
    println!("\n     |     |     ");
    println!("  1  |  2  |  3  ");
    println!("_____|_____|_____");
    println!("     |     |     ");
    println!("  4  |  5  |  6  ");
    println!("_____|_____|_____");
    println!("     |     |     ");
    println!("  7  |  8  |  9  ");
    println!("     |     |     \n");
}

fn get_player_input() -> usize {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse::<usize>() {
            Ok(num) => return num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        }
    }
}

fn check_winner(board: &[char; 9], player: char) -> bool {
    let winning_combinations = [
        [0, 1, 2], // Top row
        [3, 4, 5], // Middle row
        [6, 7, 8], // Bottom row
        [0, 3, 6], // Left column
        [1, 4, 7], // Middle column
        [2, 5, 8], // Right column
        [0, 4, 8], // Diagonal top-left to bottom-right
        [2, 4, 6], // Diagonal top-right to bottom-left
    ];

    winning_combinations.iter().any(|combo| {
        board[combo[0]] == player && board[combo[1]] == player && board[combo[2]] == player
    })
}
