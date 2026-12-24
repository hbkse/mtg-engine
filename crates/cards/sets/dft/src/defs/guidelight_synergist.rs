use crate::helpers::*;
use crate::ids::GUIDELIGHT_SYNERGIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Guidelight Synergist: Flying
// This creature gets +1/+0 for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUIDELIGHT_SYNERGIST,
        "Guidelight Synergist",
        "{3}{W}",
        &["Robot", "Artificer"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: artifacts_you_control(),
        toughness: Amount::Fixed(0),
    }))
}
