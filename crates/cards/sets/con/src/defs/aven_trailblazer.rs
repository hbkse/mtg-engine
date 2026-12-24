use crate::helpers::*;
use crate::ids::AVEN_TRAILBLAZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aven Trailblazer: Flying
// Domain — Aven Trailblazer's toughness is equal to the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_TRAILBLAZER,
        "Aven Trailblazer",
        "{2}{W}",
        &["Bird", "Soldier"],
        2,
        0,
    )
    .star_pt(false, true)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Fixed(2),
            toughness: domain(),
        },
    ))
}
