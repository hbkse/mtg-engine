use crate::ids::DAEMOGOTH_TITAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Daemogoth Titan: Whenever this creature attacks or blocks, sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAEMOGOTH_TITAN,
        "Daemogoth Titan",
        "{B/G}{B/G}{B/G}{B/G}",
        &["Demon"],
        11,
        10,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature attacks or blocks, sacrifice a creature."),
    )
}
