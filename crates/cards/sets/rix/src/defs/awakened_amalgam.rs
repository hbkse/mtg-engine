use crate::ids::AWAKENED_AMALGAM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Awakened Amalgam: Awakened Amalgam's power and toughness are each equal to the number of differently named lands you control.
pub fn card() -> CardDefinition {
    let named = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    CardDefinition::creature(
        AWAKENED_AMALGAM,
        "Awakened Amalgam",
        "{4}",
        &["Golem"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: named(),
            toughness: named(),
        },
    ))
}
