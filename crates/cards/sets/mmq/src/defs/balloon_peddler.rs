use crate::helpers::*;
use crate::ids::BALLOON_PEDDLER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Balloon Peddler: {U}, {T}, Discard a card: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALLOON_PEDDLER,
        "Balloon Peddler",
        "{2}{U}",
        &["Human", "Spellshaper"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{U}, {T}, Discard a card: Target creature gains flying until end of turn."),
    )
}
