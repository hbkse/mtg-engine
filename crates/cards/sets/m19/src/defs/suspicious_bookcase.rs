use crate::helpers::*;
use crate::ids::SUSPICIOUS_BOOKCASE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Suspicious Bookcase: Defender
// {3}, {T}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUSPICIOUS_BOOKCASE,
        "Suspicious Bookcase",
        "{2}",
        &["Wall"],
        0,
        4,
    )
    .also_type(Artifact)
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{3}, {T}: Target creature can't be blocked this turn."),
    )
}
