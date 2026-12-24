use crate::helpers::*;
use crate::ids::RALLY_OF_WINGS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Rally of Wings: Untap all creatures you control. Creatures you control with flying get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_OF_WINGS, "Rally of Wings", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(creatures_you_control())),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().with_keyword(Keyword::Flying)),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ]),
    )
}
