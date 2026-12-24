use crate::helpers::*;
use crate::ids::THE_AKROAN_WAR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::{DamageTo, Effect, ForAsLongAs, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Akroan War: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Gain control of target creature for as long as this Saga remains on the battlefield.
// II — Until your next turn, creatures your opponents control attack each combat if able.
// III — Each tapped creature deals damage to itself equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_AKROAN_WAR, "The Akroan War", "{3}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature()],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::SourceRemainsOnBattlefield,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    }),
                },
            )
            .with_text("I — Gain control of target creature for as long as this Saga remains on the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Rule 611.2c: also the creatures that enter later.
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::Restriction {
                        filter: opponents_creatures(),
                        restriction: Restriction::AttacksEachCombatIfAble,
                    }),
                ]))),
            )
            .with_text("II — Until your next turn, creatures your opponents control attack each combat if able."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::ForEachObject {
                    what: Objects::Matching(ObjectFilter::creature().tapped(true)),
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::Affected,
                        to: DamageTo::Each(ObjectFilter::creature().affected()),
                        amount: Amount::Quantity {
                            of: Objects::Affected,
                            what: Quantity::Power,
                        },
                    }),
                },
            )
            .with_text("III — Each tapped creature deals damage to itself equal to its power."),
        )
}
