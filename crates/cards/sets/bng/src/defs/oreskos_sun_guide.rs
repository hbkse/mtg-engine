use crate::ids::ORESKOS_SUN_GUIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Oreskos Sun Guide: Inspired — Whenever this creature becomes untapped, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORESKOS_SUN_GUIDE,
        "Oreskos Sun Guide",
        "{1}{W}",
        &["Cat", "Monk"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you gain 2 life."),
    )
}
