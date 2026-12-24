use crate::helpers::*;
use crate::ids::SNAPPING_SAILBACK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Snapping Sailback: Flash
// Enrage — Whenever this creature is dealt damage, put a +1/+1 counter on it. (It must survive the damage to get the counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNAPPING_SAILBACK,
        "Snapping Sailback",
        "{4}{G}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Enrage — Whenever this creature is dealt damage, put a +1/+1 counter on it."),
    )
}
