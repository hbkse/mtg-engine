use crate::ids::FLESHBAG_MARAUDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fleshbag Marauder: When this creature enters, each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLESHBAG_MARAUDER,
        "Fleshbag Marauder",
        "{2}{B}",
        &["Zombie", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, each player sacrifices a creature of their choice."),
    )
}
