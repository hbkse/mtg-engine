use crate::helpers::*;
use crate::ids::MIIRYM_SENTINEL_WYRM;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Miirym, Sentinel Wyrm: Flying, ward {2}
// Whenever another nontoken Dragon you control enters, create a token that's a copy of it, except the token isn't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIIRYM_SENTINEL_WYRM,
        "Miirym, Sentinel Wyrm",
        "{3}{G}{U}{R}",
        &["Dragon", "Spirit"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Dragon")
                    .you_control()
                    .token(false)
                    .other(),
            ),
            vec![],
            token_copy(
                Objects::Triggering,
                CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
            ),
        )
        .with_text("Whenever another nontoken Dragon you control enters, create a token that's a copy of it, except the token isn't legendary."),
    )
}
