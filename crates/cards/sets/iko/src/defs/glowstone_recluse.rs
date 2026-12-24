use crate::ids::GLOWSTONE_RECLUSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Glowstone Recluse: Mutate {3}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Reach
// Whenever this creature mutates, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOWSTONE_RECLUSE,
        "Glowstone Recluse",
        "{2}{G}",
        &["Spider"],
        2,
        3,
    )
    .mutate("{3}{G}")
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Whenever this creature mutates, put two +1/+1 counters on it."),
    )
}
