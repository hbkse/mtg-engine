use crate::helpers::*;
use crate::ids::FIREMANE_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Firemane Avenger: Battalion — Whenever this creature and at least two other creatures attack, this creature deals 3 damage to any target and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIREMANE_AVENGER, "Firemane Avenger", "{2}{R}{W}", &["Angel"], 3, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(battalion(), vec![TargetSpec::any_target()], Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]))
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, this creature deals 3 damage to any target and you gain 3 life."),
    )
}
