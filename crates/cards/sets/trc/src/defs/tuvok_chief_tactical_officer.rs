use crate::ids::TUVOK_CHIEF_TACTICAL_OFFICER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Tuvok, Chief Tactical Officer: Flash
// When Tuvok enters during the declare attackers step, choose up to two target attacking creatures. For each of them, you may reselect which player or permanent that creature is attacking. (A creature can't attack its controller.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUVOK_CHIEF_TACTICAL_OFFICER,
        "Tuvok, Chief Tactical Officer",
        "{2}{U}",
        &["Vulcan", "Officer"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::DuringStep(Step::DeclareAttackers),
            vec![
                TargetSpec::object(ObjectFilter::creature().attacking()).optional(),
                TargetSpec::object(ObjectFilter::creature().attacking())
                    .optional()
                    .different_from_target(0),
            ],
            // Rule 508.7: for each of them in turn, choosing what it already
            // attacks is not reselecting.
            Effect::seq(vec![
                Effect::ReselectAttacked(Objects::Target(0)),
                Effect::ReselectAttacked(Objects::Target(1)),
            ]),
        )
        .with_text("When Tuvok enters during the declare attackers step, choose up to two target attacking creatures. For each of them, you may reselect which player or permanent that creature is attacking."),
    )
}
