use crate::ids::LESSER_GARGADON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lesser Gargadon: Whenever this creature attacks or blocks, sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LESSER_GARGADON,
        "Lesser Gargadon",
        "{2}{R}{R}",
        &["Beast"],
        6,
        4,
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
                filter: ObjectFilter::permanent().with_type(Land),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature attacks or blocks, sacrifice a land."),
    )
}
