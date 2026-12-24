use crate::helpers::*;
use crate::ids::INTRODUCTION_TO_ANNIHILATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Introduction to Annihilation: Exile target nonland permanent. Its controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        INTRODUCTION_TO_ANNIHILATION,
        "Introduction to Annihilation",
        "{5}",
    )
    .with_subtypes(&["Lesson"])
    .spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::DrawCards {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
