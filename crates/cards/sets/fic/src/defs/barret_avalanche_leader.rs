use crate::helpers::*;
use crate::ids::BARRET_AVALANCHE_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Barret, Avalanche Leader: Reach
// Avalanche! — Whenever an Equipment you control enters, create a 2/2 red Rebel creature token.
// At the beginning of combat on your turn, attach up to one target Equipment you control to target Rebel you control.
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment").you_control();
    CardDefinition::creature(BARRET_AVALANCHE_LEADER, "Barret, Avalanche Leader", "{2}{R}{G}", &["Human", "Rebel"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::enters(equipment()),
                vec![],
                Effect::create_tokens(token("fic", token_ids::REBEL), 1),
            )
            .with_text("Avalanche! — Whenever an Equipment you control enters, create a 2/2 red Rebel creature token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![
                    TargetSpec::object(equipment()).optional(),
                    TargetSpec::object(ObjectFilter::permanent().subtype("Rebel").you_control())
                        .separate_word(),
                ],
                Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::Target(1),
                },
            )
            .with_text("At the beginning of combat on your turn, attach up to one target Equipment you control to target Rebel you control."),
        )
}
