use crate::helpers::*;
use crate::ids::STALWART_PATHLIGHTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Stalwart Pathlighter: Vigilance
// Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, creatures you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALWART_PATHLIGHTER,
        "Stalwart Pathlighter",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            coven(),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Indestructible,
            ),
        )
        .with_text("Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, creatures you control gain indestructible until end of turn."),
    )
}
