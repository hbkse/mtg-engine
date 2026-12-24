use crate::helpers::*;
use crate::ids::TIMBER_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Timber Paladin: As long as this creature is enchanted by exactly one Aura, it has base power and toughness 3/3.
// As long as this creature is enchanted by exactly two Auras, it has base power and toughness 5/5 and vigilance.
// As long as this creature is enchanted by three or more Auras, it has base power and toughness 10/10, vigilance, and trample.
pub fn card() -> CardDefinition {
    let auras = || {
        count(
            ObjectFilter::permanent()
                .subtype("Aura")
                .attached_to(ObjectFilter::attached_self()),
        )
    };
    let has = |pt: i32, keywords: &[Keyword]| StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached_self(),
        changes: CharacteristicChanges {
            set_base_pt: Some((pt, pt)),
            add_abilities: keywords.iter().map(|k| Ability::Keyword(*k)).collect(),
            ..Default::default()
        },
    };
    CardDefinition::creature(
        TIMBER_PALADIN,
        "Timber Paladin",
        "{1}{G}",
        &["Knight"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_long_as(
        Condition::AmountEquals {
            amount: auras(),
            n: 1,
        },
        has(3, &[]),
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountEquals {
            amount: auras(),
            n: 2,
        },
        has(5, &[Keyword::Vigilance]),
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: auras(),
            n: 3,
        },
        has(10, &[Keyword::Vigilance, Keyword::Trample]),
    ))
}
