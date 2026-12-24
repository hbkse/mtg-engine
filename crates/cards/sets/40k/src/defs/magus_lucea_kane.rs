use crate::helpers::*;
use crate::ids::MAGUS_LUCEA_KANE;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Magus Lucea Kane: Spiritual Leader — At the beginning of combat on your turn, put a +1/+1 counter on target creature.
// Psychic Stimulus — {T}: Add {C}{C}. When you next cast a spell with {X} in its mana cost or activate an ability with {X} in its activation cost this turn, copy that spell or ability. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_LUCEA_KANE,
        "Magus Lucea Kane",
        "{1}{G}{U}{R}",
        &["Human", "Tyranid", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("Spiritual Leader — At the beginning of combat on your turn, put a +1/+1 counter on target creature."),
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                    Trigger::casts(Who::You, ObjectFilter::spell().x_in_mana_cost()),
                    Trigger::On(
                        EventFilter::new(EventKind::AbilityActivated)
                            .by(Who::You)
                            .with(EventPredicate::XInCost)
                            .with(EventPredicate::IncludingManaAbilities),
                    ),
                ]))),
                // Each copy instruction finds only its own kind: a spell cast
                // is what the event was about, an ability its other object.
                Effect::seq(vec![
                    Effect::copy_spell(Objects::Triggering),
                    Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    },
                ]),
            )
            .this_turn(),
        ]),
    ))
}
