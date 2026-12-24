use crate::ids::DEVOURING_STROSSUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Devouring Strossus: Flying, trample
// At the beginning of your upkeep, sacrifice a creature.
// Sacrifice a creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOURING_STROSSUS,
        "Devouring Strossus",
        "{5}{B}{B}{B}",
        &["Phyrexian", "Horror"],
        9,
        9,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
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
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice a creature: Regenerate this creature."),
    )
}
