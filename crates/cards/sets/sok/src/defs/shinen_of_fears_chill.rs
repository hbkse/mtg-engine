use crate::helpers::*;
use crate::ids::SHINEN_OF_FEARS_CHILL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Fear;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Shinen of Fear's Chill: This creature can't block.
// Channel — {1}{B}, Discard this card: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHINEN_OF_FEARS_CHILL,
        "Shinen of Fear's Chill",
        "{4}{B}",
        &["Spirit"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(channel(
        "{1}{B}",
        vec![TargetSpec::creature()],
        Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        "Channel — {1}{B}, Discard this card: Target creature can't block this turn.",
    ))
}
