use crate::helpers::*;
use crate::ids::IRMA_PART_TIME_MUTANT;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Irma, Part-Time Mutant: At the beginning of combat on your turn, Irma becomes a copy of up to one other target creature you control, except her name is Irma, Part-Time Mutant and she has this ability. Then put a +1/+1 counter on her.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRMA_PART_TIME_MUTANT, "Irma, Part-Time Mutant", "{2}{U}", &["Human", "Mutant", "Shapeshifter"], 1, 1)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control().other()).optional()],
                Effect::seq(vec![
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::Target(0),
                        except: CopyExceptions {
                            name: Some("Irma, Part-Time Mutant".to_string()),
                            ..Default::default()
                        },
                        keep_this_ability: true,
                        until_end_of_turn: false,
                    },
                    Effect::plus_one_counters_on_self(1),
                ]),
            )
            .with_text("At the beginning of combat on your turn, Irma becomes a copy of up to one other target creature you control, except her name is Irma, Part-Time Mutant and she has this ability. Then put a +1/+1 counter on her."),
        )
}
