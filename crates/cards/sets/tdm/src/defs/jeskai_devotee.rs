use crate::helpers::*;
use crate::ids::JESKAI_DEVOTEE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Jeskai Devotee: Flurry — Whenever you cast your second spell each turn, this creature gets +1/+1 until end of turn.
// {1}: Add {U}, {R}, or {W}. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESKAI_DEVOTEE,
        "Jeskai Devotee",
        "{1}{R}",
        &["Orc", "Monk"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(devotee_mana([Blue, Red, White]))
}
