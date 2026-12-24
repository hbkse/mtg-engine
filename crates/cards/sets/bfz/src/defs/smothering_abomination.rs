use crate::helpers::*;
use crate::ids::SMOTHERING_ABOMINATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Smothering Abomination: Devoid (This card has no color.)
// Flying
// At the beginning of your upkeep, sacrifice a creature.
// Whenever you sacrifice a creature, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOTHERING_ABOMINATION,
        "Smothering Abomination",
        "{2}{B}{B}",
        &["Eldrazi"],
        4,
        3,
    )
    .devoid()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice a creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you sacrifice a creature, draw a card."),
    )
}
