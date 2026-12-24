use crate::ids::JIN_GITAXIAS_PROGRESS_TYRANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jin-Gitaxias, Progress Tyrant: Whenever you cast an artifact, instant, or sorcery spell, copy that spell. You may choose new targets for the copy. This ability triggers only once each turn. (A copy of a permanent spell becomes a token.)
// Whenever an opponent casts an artifact, instant, or sorcery spell, counter that spell. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let spell = || {
        ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Instant, CardType::Sorcery])
    };
    CardDefinition::creature(
        JIN_GITAXIAS_PROGRESS_TYRANT,
        "Jin-Gitaxias, Progress Tyrant",
        "{5}{U}{U}",
        &["Phyrexian", "Praetor"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::casts(Who::You, spell()),
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Whenever you cast an artifact, instant, or sorcery spell, copy that spell. You may choose new targets for the copy. This ability triggers only once each turn. (A copy of a permanent spell becomes a token.)"),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::casts(Who::Opponent, spell()),
            vec![],
            Effect::counter(Objects::Triggering),
        )
        .with_text("Whenever an opponent casts an artifact, instant, or sorcery spell, counter that spell. This ability triggers only once each turn."),
    )
}
