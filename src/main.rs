use std::io;

struct Board{
    fields:[States;9]
}
impl Board{
    fn new() -> Self{
        Board{fields:[States::Empty; 9]}
    }
    fn check_winner(&self)-> Option<Winner>{
    
        let mut top_row = 0;
        let mut mid_row = 0;
        let mut bottom_row = 0;
        let mut left_col = 0;
        let mut mid_col = 0;
        let mut right_col = 0;
        let mut tl_br = 0;
        let mut bl_tr = 0;
        if self.fields[0] == States::Cross{
            top_row += 1;
            left_col += 1;
            tl_br += 1;
        }
        if self.fields[0] == States::Circle{
            top_row -= 1;
            left_col -= 1;
            tl_br -= 1;
        }
        if self.fields[1] == States::Cross{
            top_row += 1;
            mid_col += 1;
        }
        if self.fields[1] == States::Circle{
            top_row -= 1;
            mid_col -= 1;
        }
        if self.fields[2] == States::Cross{
            top_row += 1;
            right_col += 1;
            bl_tr += 1;
        }
        if self.fields[2] == States::Circle{
            top_row -= 1;
            right_col -= 1;
            bl_tr -= 1;
        }
        if self.fields[3] == States::Cross{
            mid_row += 1;
            left_col += 1;
        }
        if self.fields[3] == States::Circle{
            mid_row -= 1;
            left_col -= 1;
        }
        if self.fields[4] == States::Cross{
            mid_row += 1;
            mid_col += 1;
            tl_br += 1;
            bl_tr += 1;
        }
        if self.fields[4] == States::Circle{
            mid_row -= 1;
            mid_col -= 1;
            tl_br -= 1;
            bl_tr -= 1;
        }
        if self.fields[5] == States::Cross{
            mid_row += 1;
            right_col += 1;
        }
        if self.fields[5] == States::Circle{
            mid_row -= 1;
            right_col -= 1;
        }
        if self.fields[6] == States::Cross{
            bottom_row += 1;
            left_col += 1;
            bl_tr += 1;
        }
        if self.fields[6] == States::Circle{
            bottom_row -= 1;
            left_col -= 1;
            bl_tr -= 1;
        }
        if self.fields[7] == States::Cross{
            bottom_row += 1;
            mid_col += 1;
        }
        if self.fields[7] == States::Circle{
            bottom_row -= 1;
            mid_col -= 1;
        }
        if self.fields[8] == States::Cross{
            bottom_row += 1;
            right_col += 1;
            tl_br += 1;
        }
        if self.fields[8] == States::Circle{
            bottom_row -= 1;
            right_col -= 1;
            tl_br -= 1;
        }

        let vars = [top_row, mid_row, bottom_row, left_col, mid_col, right_col, tl_br, bl_tr];
        if vars.contains(&3){
            return Some(Winner::Cross);
        }
        else if vars.contains(&-3){
            return Some(Winner::Circle);
        }
        else if self.fields.contains(&States::Empty){
            return None;
        }
        else {
            return Some(Winner::Draw);
        }
    }
    fn step(&mut self, state: &States, user_field: i32)-> bool{
        if self.fields[user_field as usize] != States::Empty{
            self.fields[user_field as usize] = *state;
            return true;
        } 
        return false;

    }
    fn draw_board(){
        println!("0|1|2");
        println!("-----");
        println!("3|4|5");
        println!("-----");
        println!("6|7|8");
    }
}
#[derive(Copy, Clone, PartialEq)]
enum States{
    Empty, 
    Circle,
    Cross
}

enum Winner{ 
    Circle,
    Cross, 
    Draw
}

fn main() {
    draw_board();
    let mut board = Board::new();
    let mut player = States::Cross;
    loop {
        let user_field= get_user_input();
        board.step(&player, user_field);
        player = switch_player(&player);
        match board.check_winner() {
            Some(Winner::Cross) => {
                println!("X wins!");
                break;
            },
            Some(Winner::Circle) => {
                println!("O wins!");
                break;
            },
            Some(Winner::Draw) => {
                println!("It's a draw!");
                break;
            },
            None => {}
        }
    }
}

fn draw_board(){
    println!("0|1|2");
    println!("-----");
    println!("3|4|5");
    println!("-----");
    println!("6|7|8");
}

fn get_user_input()-> i32{
    println!("Gib eine Zahl von 1 bis 9 ein!");
    let user_field: i32 = {
            let mut temp = String::new();
            io::stdin().read_line(&mut temp).expect("Fehler beim Lesen");
            temp.trim().parse().expect("Keine gültige Zahl!")
        };
        return user_field;
}

fn switch_player(state: &States) -> States{
    match state {
        States::Cross => States::Circle,
        _ => States::Cross,
    }
}
