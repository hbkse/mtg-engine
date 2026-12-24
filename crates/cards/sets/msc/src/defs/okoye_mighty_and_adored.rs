use crate::helpers::*;
use crate::ids::OKOYE_MIGHTY_AND_ADORED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Okoye, Mighty and Adored: When Okoye enters, you become the monarch.
// At the beginning of combat on your turn, put a +1/+1 counter on target creature. Whenever that creature attacks the monarch this turn, it gains double strike and trample until end of turn.
pub fn card() -> CardDefinition {
    // "That creature" is fixed as the delayed trigger is created (603.7c).
    let that_creature = ObjectFilter::creature().with(Predicate::IsTarget(0));
    CardDefinition::creature(OKOYE_MIGHTY_AND_ADORED, "Okoye, Mighty and Adored", "{2}{G}{W}", &["Human", "Warrior", "Hero"], 3, 3)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When Okoye enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    plus_one(Objects::Target(0), 1),
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(
                            that_creature.attacking_player(ControllerFilter::Monarch),
                        ))),
                        Effect::seq(vec![
                            Effect::gain_keyword(Objects::Triggering, Keyword::DoubleStrike),
                            Effect::gain_keyword(Objects::Triggering, Keyword::Trample),
                        ]),
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature. Whenever that creature attacks the monarch this turn, it gains double strike and trample until end of turn."),
        )
}
