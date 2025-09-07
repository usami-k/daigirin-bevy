use bevy::prelude::*;

fn main() {
    App::new()
        .add_systems(Startup, setup)
        .add_systems(Update, hello)
        .run();
}

#[derive(Component)]
struct Person {
    name: String,
}

fn setup(mut commands: Commands) {
    commands.spawn(Person { name: "Alice".to_string() });
    commands.spawn(Person { name: "Bob".to_string() });
}

fn hello(query: Query<&Person>) {
    for person in &query {
        println!("Hello, {}!", person.name);
    }
}
