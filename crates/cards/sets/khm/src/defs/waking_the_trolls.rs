use crate::helpers::*;
use crate::ids::WAKING_THE_TROLLS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Waking the Trolls: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy target land.
// II — Put target land card from a graveyard onto the battlefield under your control.
// III — Choose target opponent. If they control fewer lands than you, create a number of 4/4 green Troll Warrior creature tokens with trample equal to the difference.
pub fn card() -> CardDefinition {
    let lands = |filter: ObjectFilter| count(filter.with_type(CardType::Land));
    let difference = || {
        Amount::Minus(
            Box::new(lands(ObjectFilter::permanent().you_control())),
            Box::new(lands(
                ObjectFilter::permanent().controlled_by(ControllerFilter::TargetPlayer(0)),
            )),
        )
    };
    CardDefinition::saga(WAKING_THE_TROLLS, "Waking the Trolls", "{4}{R}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Destroy target land."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(
                    ObjectFilter::in_zone(FilterZone::Graveyard)
                        .with_type(CardType::Land)
                        .for_any_player(),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
            )
            .with_text("II — Put target land card from a graveyard onto the battlefield under your control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::opponent()],
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: difference(),
                        n: 1,
                    },
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("khm", token_ids::TROLL_WARRIOR),
                        difference(),
                    ),
                ),
            )
            .with_text("III — Choose target opponent. If they control fewer lands than you, create a number of 4/4 green Troll Warrior creature tokens with trample equal to the difference."),
        )
}
