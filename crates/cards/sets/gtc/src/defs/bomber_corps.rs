use crate::helpers::*;
use crate::ids::BOMBER_CORPS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bomber Corps: Battalion — Whenever this creature and at least two other creatures attack, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOMBER_CORPS, "Bomber Corps", "{1}{R}", &["Human", "Soldier"], 1, 2)
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(battalion(), vec![TargetSpec::any_target()], Effect::damage(1, 0))
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature deals 1 damage to any target."),
    )
}
