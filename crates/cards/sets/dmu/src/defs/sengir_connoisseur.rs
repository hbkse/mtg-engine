use crate::ids::SENGIR_CONNOISSEUR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Sengir Connoisseur: Flying
// Whenever one or more other creatures die, put a +1/+1 counter on this creature. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENGIR_CONNOISSEUR,
        "Sengir Connoisseur",
        "{3}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::dies(ObjectFilter::creature().other())),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever one or more other creatures die, put a +1/+1 counter on this creature. This ability triggers only once each turn."),
    )
}
