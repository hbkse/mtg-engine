use crate::helpers::*;
use crate::ids::CHEERING_CROWD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Cheering Crowd: At the beginning of each player's first main phase, that player may put a +1/+1 counter on this creature. If they do, they add {C} for each counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHEERING_CROWD,
        "Cheering Crowd",
        "{1}{R/G}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::Any),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            plus_one_counter(Objects::This),
                            // The mana goes to "that player" (they add it).
                            Effect::produce(ManaProduce::ChoiceCounted {
                                options: vec![ManaType::Colorless],
                                count: Amount::Quantity {
                                    of: Objects::This,
                                    what: Quantity::TotalCounters,
                                },
                            }),
                        ])),
                    }),
                }),
            },
        )
        .with_text("At the beginning of each player's first main phase, that player may put a +1/+1 counter on this creature. If they do, they add {C} for each counter on it."),
    )
}
