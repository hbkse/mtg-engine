use crate::ids::NOVICE_OCCULTIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Novice Occultist: When this creature dies, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOVICE_OCCULTIST,
        "Novice Occultist",
        "{1}{B}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::draw(1),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        ]))
        .with_text("When this creature dies, you draw a card and you lose 1 life."),
    )
}
