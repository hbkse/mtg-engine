use crate::helpers::*;
use crate::ids::SHINEN_OF_FURYS_FIRE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Shinen of Fury's Fire: Haste
// Channel — {R}, Discard this card: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHINEN_OF_FURYS_FIRE,
        "Shinen of Fury's Fire",
        "{2}{R}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(channel(
        "{R}",
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        "Channel — {R}, Discard this card: Target creature gains haste until end of turn.",
    ))
}
