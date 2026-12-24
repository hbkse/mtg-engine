use crate::ids::FLYING_OCTOBOT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Flying Octobot: Flying
// Whenever another Villain you control enters, put a +1/+1 counter on this creature. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLYING_OCTOBOT,
        "Flying Octobot",
        "{1}{U}",
        &["Robot", "Villain"],
        1,
        1,
    )
    .also_type(Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::enters(ObjectFilter::permanent().subtype("Villain").you_control().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another Villain you control enters, put a +1/+1 counter on this creature. This ability triggers only once each turn."),
    )
}
