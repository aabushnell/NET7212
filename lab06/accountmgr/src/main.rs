use accountmgr::Account;

fn main() {
  let user1 = Account::new("zack", "cne3bfvkw5eerv30jy3990yz0w");
  let user2 = "sam:bf6ddgabh6jghr89beyg3gn7e8".parse::<Account>().unwrap();
  let user1_name = &user1.username;
  let user2_name = &user2.username;
  println!("let's welcome our new users: {user1_name} and {user2_name}");
}
