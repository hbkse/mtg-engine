use crate::helpers::*;
use crate::ids::PLATED_ONSLAUGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Plated Onslaught: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Creatures you control get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLATED_ONSLAUGHT, "Plated Onslaught", "{3}{W}{W}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        ))
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
        )
}
