use crate::helpers::*;
use crate::ids::SHEOLDRED_THE_APOCALYPSE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Sheoldred, the Apocalypse: Deathtouch
// Whenever you draw a card, you gain 2 life.
// Whenever an opponent draws a card, they lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEOLDRED_THE_APOCALYPSE,
        "Sheoldred, the Apocalypse",
        "{2}{B}{B}",
        &["Phyrexian", "Praetor"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(Trigger::draws(Who::You, None), vec![], Effect::gain_life(2))
            .with_text("Whenever you draw a card, you gain 2 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, None),
            vec![],
            lose(2, PlayerRef::Triggering),
        )
        .with_text("Whenever an opponent draws a card, they lose 2 life."),
    )
}
