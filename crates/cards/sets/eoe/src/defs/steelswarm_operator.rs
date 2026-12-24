use crate::helpers::*;
use crate::ids::STEELSWARM_OPERATOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Blue};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Steelswarm Operator: Flying
// {T}: Add {U}. Spend this mana only to cast an artifact spell.
// {T}: Add {U}{U}. Spend this mana only to activate abilities of artifact sources.
pub fn card() -> CardDefinition {
    let restricted = |mana: Vec<_>, restriction: ManaRestriction| {
        tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(mana),
            restriction: Some(restriction),
            rider: None,
            persistent: false,
        })
    };
    CardDefinition::creature(
        STEELSWARM_OPERATOR,
        "Steelswarm Operator",
        "{1}{U}",
        &["Robot", "Soldier"],
        1,
        1,
    )
    .also_type(Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(restricted(
        vec![Blue],
        ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(Artifact)),
            ..Default::default()
        },
    ))
    .with_ability(restricted(
        vec![Blue, Blue],
        ManaRestriction {
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(Artifact)),
            ..Default::default()
        },
    ))
}
