use crate::helpers::*;
use crate::ids::KARDURS_VICIOUS_RETURN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kardur's Vicious Return: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You may sacrifice a creature. When you do, this Saga deals 3 damage to any target.
// II — Each player discards a card.
// III — Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on it. It gains haste until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(KARDURS_VICIOUS_RETURN, "Kardur's Vicious Return", "{2}{B}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature().you_control(),
                    },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_target()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: mtg_engine_core::effect::Amount::Fixed(3),
                        }),
                    })),
                    otherwise: None,
                },
            )
            .with_text("I — You may sacrifice a creature. When you do, this Saga deals 3 damage to any target."),
        )
        .with_ability(
            Ability::chapter(&[2], vec![], discard_for(1, PlayerRef::EachPlayer))
                .with_text("II — Each player discards a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }.named("entered"),
                    plus_one_counter_on(Objects::named("entered")),
                    Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                        Objects::named("entered"),
                        Keyword::Haste,
                    ))),
                ]),
            )
            .with_text("III — Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on it. It gains haste until your next turn."),
        )
}
