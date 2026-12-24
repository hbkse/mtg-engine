use crate::ids::SHORT_CIRCUIT;
use mtg_engine_core::ability::{Ability, Keyword, Keyword::Flash, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Short Circuit: Flash
// Enchant artifact or creature
// As long as enchanted permanent is a creature, it gets -3/-0 and loses flying.
pub fn card() -> CardDefinition {
    let is_creature = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature(),
    };
    CardDefinition::aura(
        SHORT_CIRCUIT,
        "Short Circuit",
        "{1}{U}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(-3),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        is_creature(),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                lose_keywords: vec![Keyword::Flying],
                ..Default::default()
            },
        },
    ))
}
