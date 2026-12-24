use crate::helpers::*;
use crate::ids::CLAWS_OUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Claws Out: Affinity for Cats. Creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLAWS_OUT, "Claws Out", "{3}{W}{W}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Cat").you_control(),
        ))
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
}
