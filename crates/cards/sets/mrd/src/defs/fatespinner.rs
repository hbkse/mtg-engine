use crate::ids::FATESPINNER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::turn::Step;

// Fatespinner: At the beginning of each opponent's upkeep, that player chooses draw step, main phase, or combat phase. The player skips each instance of the chosen step or phase this turn.
pub fn card() -> CardDefinition {
    // Rule 500.11: each instance of what's chosen, this turn.
    let skips = |steps: &[Step]| {
        Effect::seq(
            steps
                .iter()
                .map(|step| {
                    Effect::player_gets(
                        PlayerRef::Triggering,
                        StaticAbility::SkipStep {
                            who: Who::You,
                            step: *step,
                        },
                    )
                })
                .collect(),
        )
    };
    CardDefinition::creature(FATESPINNER, "Fatespinner", "{1}{U}{U}", &["Human", "Wizard"], 1, 2)
.with_ability(Ability::triggered(
    Trigger::step_begins(Step::Upkeep, Who::Opponent),
    vec![],
    Effect::ChosenBy {
        chooser: PlayerRef::Triggering,
        effect: Box::new(Effect::ChoiceOf(vec![
            skips(&[Step::Draw]).worded("Draw step"),
            skips(&[Step::PrecombatMain, Step::PostcombatMain]).worded("Main phase"),
            Effect::player_gets(PlayerRef::Triggering, StaticAbility::SkipCombatPhases { who: Who::You }).worded("Combat phase"),
        ])),
    },
).with_text("At the beginning of each opponent's upkeep, that player chooses draw step, main phase, or combat phase. The player skips each instance of the chosen step or phase this turn."))
}
