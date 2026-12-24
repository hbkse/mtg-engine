use crate::helpers::*;
use crate::ids::TITHEBEARER_GIANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tithebearer Giant: When this creature enters, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITHEBEARER_GIANT,
        "Tithebearer Giant",
        "{5}{B}",
        &["Giant", "Warrior"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, you draw a card and you lose 1 life."),
    )
}
