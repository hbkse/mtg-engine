use crate::helpers::*;
use crate::ids::LAGRELLA_THE_MAGPIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Lagrella, the Magpie: When Lagrella enters, exile any number of other target creatures controlled by different players until Lagrella leaves the battlefield. When an exiled card enters under your control this way, put two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAGRELLA_THE_MAGPIE, "Lagrella, the Magpie", "{G}{W}{U}", &["Human", "Soldier"], 2, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                // One creature each player controls at most.
                vec![
                    TargetSpec::object(creatures_you_control().other()).optional(),
                    TargetSpec::object(opponents_creature()).optional(),
                ],
                Effect::seq(vec![
                    Effect::Exile {
                        what: Objects::EachTarget,
                        until_source_leaves: true,
                    }
                    .named("exiled"),
                    // Rule 610.3: "this way", as Lagrella has left; it's
                    // still there if something else puts the card onto the
                    // battlefield.
                    Effect::delayed(
                        DelayedAt::WheneverForRestOfGame(Box::new(Trigger::While {
                            trigger: Box::new(Trigger::enters(
                                ObjectFilter::permanent()
                                    .you_control()
                                    .became(Objects::named("exiled")),
                            )),
                            condition: Condition::Not(Box::new(one_exists(
                                ObjectFilter::permanent().among(Objects::This),
                            ))),
                        })),
                        plus_one(Objects::Triggering, 2),
                    ),
                ]),
            )
            .with_text("When Lagrella enters, exile any number of other target creatures controlled by different players until Lagrella leaves the battlefield. When an exiled card enters under your control this way, put two +1/+1 counters on it."),
        )
}
