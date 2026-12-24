use crate::helpers::*;
use crate::ids::RITUAL_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Ritual Guardian: Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, this creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RITUAL_GUARDIAN,
        "Ritual Guardian",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            coven(),
            vec![],
            Effect::gain_keyword(Objects::This, Lifelink),
        )
        .with_text("Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, this creature gains lifelink until end of turn."),
    )
}
