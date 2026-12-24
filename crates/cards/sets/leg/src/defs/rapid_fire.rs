use crate::ids::RAPID_FIRE;
use mtg_engine_core::ability::{Ability, Keyword, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Rapid Fire: Cast this spell only before blockers are declared.
// Target creature gains first strike until end of turn. If it doesn't have rampage, that creature gains rampage 2 until end of turn. (Whenever the creature becomes blocked, it gets +2/+2 until end of turn for each creature blocking it beyond the first.)
pub fn card() -> CardDefinition {
    // Rules 506.8b, 506.8d-e: before the declare blockers step of the turn's
    // first combat phase, or where that would have been.
    let began = |step| {
        Condition::happened_this_turn(
            EventFilter::new(EventKind::StepBegan).with(EventPredicate::Step(step)),
        )
    };
    CardDefinition::instant(RAPID_FIRE, "Rapid Fire", "{3}{W}")
        .with_ability(Ability::CastOnly(Condition::Not(Box::new(Condition::Any(
            vec![
                began(Step::DeclareBlockers),
                began(Step::EndOfCombat),
                began(Step::PostcombatMain),
            ],
        )))))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature()
                            .with_keyword_ability(KeywordAbility::Rampage, true),
                    })),
                    Effect::gain_ability(Objects::Target(0), Ability::rampage(2)),
                ),
            ]),
        )
}
