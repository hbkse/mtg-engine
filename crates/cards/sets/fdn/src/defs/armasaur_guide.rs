use crate::helpers::*;
use crate::ids::ARMASAUR_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Armasaur Guide: Vigilance. Whenever you attack with three or more creatures, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMASAUR_GUIDE,
        "Armasaur Guide",
        "{4}{W}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::triggered(
        Trigger::attack(Who::You, 3),
        vec![TargetSpec::creature().you_control()],
        plus_counter(0),
    ).with_text("Whenever you attack with three or more creatures, put a +1/+1 counter on target creature you control."))
}
