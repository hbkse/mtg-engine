use crate::helpers::*;
use crate::ids::AUDACIOUS_THIEF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Audacious Thief: Whenever this creature attacks, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUDACIOUS_THIEF,
        "Audacious Thief",
        "{2}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("Whenever this creature attacks, you draw a card and you lose 1 life."),
    )
}
