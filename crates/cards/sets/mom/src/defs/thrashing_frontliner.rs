use crate::ids::THRASHING_FRONTLINER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thrashing Frontliner: Trample
// Whenever this creature attacks a battle, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRASHING_FRONTLINER,
        "Thrashing Frontliner",
        "{1}{R}",
        &["Phyrexian", "Lizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().attacking_battle()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever this creature attacks a battle, it gets +1/+1 until end of turn."),
    )
}
