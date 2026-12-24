use crate::helpers::*;
use crate::ids::CLOCKWORK_DRAWBRIDGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Clockwork Drawbridge: Defender
// {2}{W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOCKWORK_DRAWBRIDGE,
        "Clockwork Drawbridge",
        "{W}",
        &["Wall"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}{W}, {T}: Tap target creature."),
    )
}
