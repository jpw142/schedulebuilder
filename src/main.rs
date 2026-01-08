use bevy::prelude::*;
use bevy::window::WindowMode;
use bevy::color::palettes::basic::{WHITE, BLACK, GRAY};

const width: f32 = 225.;
const height: f32 = 430.;
const border: f32 = 10.;

#[derive(Resource)]
struct SelectedEvent {
    event: Option<Entity>,
    offset: Vec2,
}

#[derive(Component)]
struct CalendarEvent {
    length: usize,
    color: Color, 
}

#[derive(Component)]
struct Draggable;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Calendar 2000".into(),
                mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.1, 0.4, 0.4))) // Teal desktop
        .insert_resource(SelectedEvent{event: None, offset: Vec2 {x: 0., y: 0.} })
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands
) {
    commands.spawn(Camera2d);
    spawn_calendar(&mut commands);

    let r = rand::random_range(0.0..=1.0);
    let g = rand::random_range(0.0..=1.0);
    let b = rand::random_range(0.0..=1.0);

    let ce = CalendarEvent { length: 1, color: Color::srgb(r, g, b)};
    spawn_event(&mut commands, ce, 0., -200., 5.)
}


fn spawn_event(
    commands: &mut Commands, 
    ce: CalendarEvent,
    x: f32, y: f32, z: f32
    ) {
    let (color, length) = (ce.color, ce.length);

    commands.spawn((
        ce,
        Sprite::from_color(color, Vec2::new(width, length as f32 * 40.)),
        Transform::from_xyz(x, y, z),
        Pickable::default(),
    ))
    .observe(event_observer);
}

fn event_observer(
    trigger: On<Pointer<Press>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    transforms: Query<&Transform>,
    windows: Query<&Window>,
    mut selected_event: ResMut<SelectedEvent>,
    ) {
    let (camera, camera_transform) = cameras.single().unwrap();
    let window = windows.single().unwrap();
    
    let cursor_pos = window.cursor_position().unwrap();
    let world_pos = camera.viewport_to_world_2d(camera_transform, cursor_pos).unwrap();

    let clicked_event = trigger.entity;
    let transform = transforms.get(clicked_event).unwrap();

    let offset = world_pos - transform.translation.xy();

    match selected_event.event {
        Some(_) => (),
        None => {
            selected_event.event = Some(clicked_event); 
            selected_event.offset = offset;
            println!("selected event");
        },
    }
}


fn spawn_calendar (
    commands: &mut Commands
    ) {
    fn spawn_cell (
        commands: &mut Commands,
        x: f32, y: f32, z: f32,
        day: &str,
        ) { 
    
        let text_font = TextFont {
            font_size: 25.0,
            ..default()
        };
        let text_justification = Justify::Center;
    
        commands.spawn((
            Text2d::new(day),
            text_font.clone(),
            TextLayout::new_with_justify(text_justification),
            TextShadow::default(),
            Transform::from_xyz(x, y + height / 2. - 15., z + 2.),
            TextColor(BLACK.into()),
        ));
        // Border top
        commands
          .spawn((
            Sprite::from_color(BLACK, Vec2::new(width + border * 2., border)),
            Transform::from_xyz(x, y + (border / 2. + height / 2.), z + 1.),
          ));
    
        // Border top bottom
        commands
          .spawn((
            Sprite::from_color(BLACK, Vec2::new(width + border * 2., border)),
            Transform::from_xyz(x, y + (border / 2. + height / 2.) - 40., z + 1.),
          ));
    
        // Border bottom
        commands
          .spawn((
            Sprite::from_color(BLACK, Vec2::new(width + border * 2., border)),
            Transform::from_xyz(x, y - (border / 2. + height / 2.), z + 1.),
          ));
        // Border right
        commands
          .spawn((
            Sprite::from_color(BLACK, Vec2::new(border, height + border * 2.)),
            Transform::from_xyz(x + (border / 2. + width / 2.), y, z + 1.),
          ));
        // Border left
        commands
          .spawn((
            Sprite::from_color(BLACK, Vec2::new(border, height + border * 2.)),
            Transform::from_xyz(x - (border / 2. + width / 2.), y, z + 1.),
          ));
    
        for i in 1..10 {
            commands
              .spawn((
                Sprite::from_color(GRAY, Vec2::new(width, border / 2.)),
                Transform::from_xyz(x, y + (border / 2. + height / 2.) - 40. - (i as f32 * 40.), z + 1.),
              ));
        }

    // Calendar Middle
    commands
      .spawn((
        Sprite::from_color(WHITE, Vec2::new(width, height)),
        Transform::from_xyz(x, y, z),
        Pickable::default(),
      ));
}
    spawn_cell(commands, -750., 300., 0., "sunday");
    spawn_cell(commands, -500., 300., 0., "monday");
    spawn_cell(commands, -250., 300., 0., "tuesday");
    spawn_cell(commands, 0., 300., 0., "wednesday" );
    spawn_cell(commands, 250., 300., 0., "thursday");
    spawn_cell(commands, 500., 300., 0., "friday");
    spawn_cell(commands, 750., 300., 0., "saturday");
}


//fn change_color_on_hover(
//  hover: On<Pointer<Over>>,
//  mut sprites: Query<&mut Sprite>,
//) {
//  let mut sprite = sprites.get_mut(hover.entity).unwrap();
//
//  sprite.color = YELLOW.into();
//}

