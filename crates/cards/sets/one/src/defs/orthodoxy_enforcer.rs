use crate::helpers::*;
use crate::ids::ORTHODOXY_ENFORCER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Orthodoxy Enforcer: Vigilance
// This creature gets +2/+0 as long as you control two or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORTHODOXY_ENFORCER,
        "Orthodoxy Enforcer",
        "{3}{W}",
        &["Phyrexian", "Cleric"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::as_long_as(
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            2,
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
