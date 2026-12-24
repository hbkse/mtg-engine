use crate::helpers::*;
use crate::ids::SPINED_FLUKE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Spined Fluke: When this creature enters, sacrifice a creature.
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINED_FLUKE,
        "Spined Fluke",
        "{2}{B}",
        &["Worm", "Horror"],
        5,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, sacrifice a creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
