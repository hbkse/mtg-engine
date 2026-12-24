use crate::helpers::*;
use crate::ids::TUINVALE_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Tuinvale Guide: Flying
// Celebration — This creature gets +1/+0 and has lifelink as long as two or more nonland permanents entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUINVALE_GUIDE,
        "Tuinvale Guide",
        "{3}{W}",
        &["Faerie", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        celebration(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        celebration(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
}
