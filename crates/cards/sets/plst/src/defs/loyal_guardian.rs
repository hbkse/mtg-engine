use crate::helpers::*;
use crate::ids::LOYAL_GUARDIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::*;

// Loyal Guardian: Trample
// Lieutenant — At the beginning of combat on your turn, if you control your commander, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOYAL_GUARDIAN, "Loyal Guardian", "{4}{G}", &["Rhino"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        // Lieutenant is an ability word (207.2c). Rule 903.3: outside a
        // Commander game nobody has a commander, and it never triggers.
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                control_at_least(
                    ObjectFilter::permanent()
                        .commander()
                        .owned_by(ControllerFilter::You),
                    1,
                ),
                vec![],
                plus_one_counter(Objects::Matching(creatures_you_control())),
            )
            .with_text("Lieutenant — At the beginning of combat on your turn, if you control your commander, put a +1/+1 counter on each creature you control."),
        )
}
