use crate::ids::KARLACH_FURY_OF_AVERNUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Karlach, Fury of Avernus: Whenever you attack, if it's the first combat phase of the turn, untap all attacking creatures. They gain first strike until end of turn. After this phase, there is an additional combat phase.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KARLACH_FURY_OF_AVERNUS, "Karlach, Fury of Avernus", "{4}{R}", &["Tiefling", "Barbarian"], 5, 4)
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(
        // Rule 603.4: the first combat phase is the one whose beginning of
        // combat step is the only one this turn.
        Ability::triggered_if(
            Trigger::attack(Who::You, 1),
            Condition::AmountEquals {
                amount: Amount::count_this_turn(
                    EventFilter::new(EventKind::StepBegan)
                        .with(EventPredicate::Step(Step::BeginningOfCombat)),
                ),
                n: 1,
            },
            vec![],
            Effect::seq(vec![
                Effect::call(
                    "attackers",
                    Objects::Matching(ObjectFilter::creature().attacking()),
                ),
                Effect::Untap(Objects::named("attackers")),
                Effect::gain_keyword(Objects::named("attackers"), Keyword::FirstStrike),
                // Rule 500.8.
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever you attack, if it's the first combat phase of the turn, untap all attacking creatures. They gain first strike until end of turn. After this phase, there is an additional combat phase."),
    )
}
