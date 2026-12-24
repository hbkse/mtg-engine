use crate::helpers::*;
use crate::ids::ELSPETH_CONQUERS_DEATH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elspeth Conquers Death: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Exile target permanent an opponent controls with mana value 3 or greater.
// II — Noncreature spells your opponents cast cost {2} more to cast until your next turn.
// III — Return target creature or planeswalker card from your graveyard to the battlefield. Put a +1/+1 counter or a loyalty counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        ELSPETH_CONQUERS_DEATH,
        "Elspeth Conquers Death",
        "{3}{W}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .opponent_controls()
                    .min_mana_value(3),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("I — Exile target permanent an opponent controls with mana value 3 or greater."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            // Rules 601.2f / 611.2a: a cost increase from a resolved
            // ability, lasting until your next turn.
            Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::CostIncrease {
                    spells: noncreature_spell().opponent_controls(),
                    amount: 2,
                },
            ))),
        )
        .with_text("II — Noncreature spells your opponents cast cost {2} more to cast until your next turn."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Creature, CardType::Planeswalker]),
            )],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                // Either kind, on either (the controller's choice).
                Effect::ChoiceOf(vec![
                    put_counters(Objects::named("entered"), CounterKind::PlusOnePlusOne, 1),
                    put_counters(Objects::named("entered"), CounterKind::Loyalty, 1),
                ]),
            ]),
        )
        .with_text("III — Return target creature or planeswalker card from your graveyard to the battlefield. Put a +1/+1 counter or a loyalty counter on it."),
    )
}
