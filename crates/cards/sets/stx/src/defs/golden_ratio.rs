use crate::helpers::*;
use crate::ids::GOLDEN_RATIO;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Golden Ratio: Draw a card for each different power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOLDEN_RATIO, "Golden Ratio", "{1}{G}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::DistinctPowers,
            },
        },
    )
}
