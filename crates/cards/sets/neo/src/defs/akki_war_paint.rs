use crate::ids::AKKI_WAR_PAINT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Akki War Paint: Enchant artifact or creature
// As long as enchanted permanent is a creature, it gets +2/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AKKI_WAR_PAINT,
        "Akki War Paint",
        "{R}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::creature(),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
}
