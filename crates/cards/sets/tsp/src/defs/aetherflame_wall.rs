use crate::helpers::*;
use crate::ids::AETHERFLAME_WALL;
use mtg_engine_core::ability::{Ability, Evasion, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Aetherflame Wall: Defender
// This creature can block creatures with shadow as though they didn't have shadow.
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERFLAME_WALL,
        "Aetherflame Wall",
        "{1}{R}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    // Rules 509.1b / 702.28b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAsThoughAttackersLacked(Evasion::Shadow),
    }))
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
