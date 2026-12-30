use bevy::prelude::*;

pub mod systems;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum PatronState {
    Idle,
    SeekingRegister,
    Queuing,
    Ordering,
    Waiting,
    Dining,
    ToTrashCan,
    Leaving,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum Craving {
    Taco,
    Pizza,
    Hamburger,
    Cheeseburger,
    Fries,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Patron {
    pub state: PatronState,
    pub hunger: f32,
    pub patience: f32,
    pub craving: Craving,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct ThoughtBubble {
    pub owner: Entity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum SpeechKind {
    Question,
    Ok,
    ToGo,
    TooSlow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum MealChoiceKind {
    EatIn,
    TakeToGo,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct MealChoice(pub MealChoiceKind);

#[derive(Component, Reflect, Clone, Debug)]
pub struct DiningTimer(pub Timer);

#[derive(Component, Reflect, Clone, Debug)]
pub struct SpeechBubble {
    pub owner: Entity,
    pub craving: Craving,
    pub kind: SpeechKind,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct VisibilityTimer(pub Timer);

#[derive(Component, Reflect, Clone, Debug)]
pub struct Bounce {
    pub amplitude: f32,
    pub frequency: f32,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct BubbleTimer {
    pub timer: Timer,
    pub current_bubble: Option<Entity>,
}
#[derive(Component, Reflect, Clone, Debug)]
pub struct QueuePosition {
    pub target: Vec2,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct FoodRequest {
    pub craving: Craving,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct OrderTimer(pub Timer);

#[derive(Component, Reflect, Clone, Debug)]
pub struct QueueVariance {
    pub offset: Vec2,
}
