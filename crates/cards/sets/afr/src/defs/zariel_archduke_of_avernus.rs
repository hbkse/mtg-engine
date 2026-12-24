use crate::helpers::{creatures_you_control, pump_all, token};
use crate::ids::ZARIEL_ARCHDUKE_OF_AVERNUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Zariel, Archduke of Avernus: +1: Creatures you control get +1/+0 and gain haste until end of turn.
// 0: Create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any target."
// −6: You get an emblem with "At the end of the first combat phase on your turn, untap target creature you control. After this phase, there is an additional combat phase."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ZARIEL_ARCHDUKE_OF_AVERNUS,
        "Zariel, Archduke of Avernus",
        "{2}{R}{R}",
        "Zariel",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                pump_all(creatures_you_control(), Amount::Fixed(1)),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
            ]),
        )
        .with_text("+1: Creatures you control get +1/+0 and gain haste until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::create_tokens(token("afr", token_ids::DEVIL), 1),
        )
        .with_text("0: Create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\""),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::triggered_if(
                        Trigger::step_begins(Step::EndOfCombat, Who::You),
                        Condition::AmountEquals {
                            amount: Amount::count_this_turn(
                                EventFilter::new(EventKind::StepBegan)
                                    .with(EventPredicate::Step(Step::BeginningOfCombat)),
                            ),
                            n: 1,
                        },
                        vec![TargetSpec::object(creatures_you_control())],
                        Effect::seq(vec![
                            Effect::Untap(Objects::Target(0)),
                            Effect::additional_combat_phase(),
                        ]),
                    )
                    .with_text("At the end of the first combat phase on your turn, untap target creature you control. After this phase, there is an additional combat phase."),
                ],
            },
        )
        .with_text("−6: You get an emblem with \"At the end of the first combat phase on your turn, untap target creature you control. After this phase, there is an additional combat phase.\""),
    )
}
