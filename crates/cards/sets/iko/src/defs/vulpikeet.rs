use crate::ids::VULPIKEET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vulpikeet: Mutate {2}{W} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flying
// Whenever this creature mutates, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VULPIKEET, "Vulpikeet", "{3}{W}", &["Fox", "Bird"], 2, 3)
        .mutate("{2}{W}")
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_mutates(),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever this creature mutates, put a +1/+1 counter on it."),
        )
}
