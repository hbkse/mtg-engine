use crate::helpers::*;
use crate::ids::ALCHEMISTS_ASSISTANT;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alchemist's Assistant: Lifelink
// Renew — {1}{B}, Exile this card from your graveyard: Put a lifelink counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALCHEMISTS_ASSISTANT, "Alchemist's Assistant", "{1}{B}", &["Monkey"], 2, 1)
        .with_keywords(&[Lifelink])
        .with_ability(renew(
            "{1}{B}",
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: named("lifelink"),
                count: Amount::Fixed(1),
            },
            "Renew — {1}{B}, Exile this card from your graveyard: Put a lifelink counter on target creature. Activate only as a sorcery.",
        ))
}
