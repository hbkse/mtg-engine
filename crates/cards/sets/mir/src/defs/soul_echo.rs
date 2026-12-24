use crate::helpers::*;
use crate::ids::SOUL_ECHO;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Echo: This enchantment enters with X echo counters on it.
// You don't lose the game for having 0 or less life.
// At the beginning of your upkeep, sacrifice this enchantment if there are no echo counters on it. Otherwise, target opponent may choose that for each 1 damage that would be dealt to you until your next upkeep, you remove an echo counter from this enchantment instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOUL_ECHO, "Soul Echo", "{X}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("echo"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(Ability::Static(StaticAbility::NoLossForZeroLife))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::opponent()],
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("echo")),
                        },
                        n: 1,
                    },
                    Effect::ChosenBy {
                        chooser: PlayerRef::Target(0),
                        effect: Box::new(Effect::Optional {
                            effect: Box::new(Effect::ForAsLongAs {
                                condition: ForAsLongAs::UntilYourNextUpkeep,
                                effect: Box::new(Effect::player_gets(
                                    PlayerRef::Controller,
                                    StaticAbility::Replace {
                                        event: ProposedEvent::damage_to_player(
                                            Who::You,
                                            None,
                                            None,
                                        ),
                                        instead: Instead::Effect(Box::new(
                                            Effect::RemoveCounters {
                                                from: Objects::This,
                                                counter: named("echo"),
                                                count: Amount::EventAmount,
                                            },
                                        )),
                                    },
                                )),
                            }),
                        }),
                    },
                    Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                ),
            )
            .with_text("At the beginning of your upkeep, sacrifice this enchantment if there are no echo counters on it. Otherwise, target opponent may choose that for each 1 damage that would be dealt to you until your next upkeep, you remove an echo counter from this enchantment instead."),
        )
}
