use crate::helpers::*;
use crate::ids::BELLOWING_AEGISAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bellowing Aegisaur: Enrage — Whenever this creature is dealt damage, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLOWING_AEGISAUR,
        "Bellowing Aegisaur",
        "{5}{W}",
        &["Dinosaur"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            plus_one_counter(Objects::Matching(creatures_you_control().other())),
        )
        .with_text("Enrage — Whenever this creature is dealt damage, put a +1/+1 counter on each other creature you control."),
    )
}
