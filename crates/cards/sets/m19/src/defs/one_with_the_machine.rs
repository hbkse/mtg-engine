use crate::ids::ONE_WITH_THE_MACHINE;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// One with the Machine: Draw cards equal to the greatest mana value among artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ONE_WITH_THE_MACHINE, "One with the Machine", "{3}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            // Rule 202.3.
            count: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent().with_type(Artifact).you_control(),
                ),
                what: Aggregate::GreatestManaValue,
            },
        },
    )
}
