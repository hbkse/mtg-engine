use crate::helpers::*;
use crate::ids::FRAYING_LINE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Fraying Line: When this artifact enters, put a rope counter on target creature you control.
// At the beginning of each player's upkeep, that player may pay {2}. If they do, they put a rope counter on a creature they control. Otherwise, exile this artifact and each creature without a rope counter on it, then remove all rope counters from all creatures.
pub fn card() -> CardDefinition {
    let rope = || named("rope");
    CardDefinition::artifact(FRAYING_LINE, "Fraying Line", "{4}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control())],
                put_counters(Objects::Target(0), rope(), 1),
            )
            .with_text("When this artifact enters, put a rope counter on target creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ForEachPlayer {
                        players: PlayerRef::Triggering,
                        effect: Box::new(Effect::seq(vec![
                            Effect::choose_objects(
                                PlayerRef::ThatPlayer,
                                ObjectFilter::creature().controlled_by_that_player(),
                                1,
                            )
                            .named("chosen"),
                            Effect::performed_by(
                                PlayerRef::ThatPlayer,
                                put_counters(Objects::named("chosen"), rope(), 1),
                            ),
                        ])),
                    })),
                    otherwise: Some(Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                            ObjectFilter::attached_self(),
                            ObjectFilter::creature()
                                .except(ObjectFilter::creature().with_counter(rope())),
                        ]))),
                        remove_all_from_each(ObjectFilter::creature(), "rope"),
                    ]))),
                },
            )
            .with_text("At the beginning of each player's upkeep, that player may pay {2}. If they do, they put a rope counter on a creature they control. Otherwise, exile this artifact and each creature without a rope counter on it, then remove all rope counters from all creatures."),
        )
}
