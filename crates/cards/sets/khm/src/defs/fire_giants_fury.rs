use crate::helpers::*;
use crate::ids::FIRE_GIANTS_FURY;
use mtg_engine_core::ability::{DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Fire Giant's Fury: Target Giant you control gets +2/+2 and gains trample until end of turn. Whenever it deals combat damage to a player this turn, exile that many cards from the top of your library. Until the end of your next turn, you may play those cards.
pub fn card() -> CardDefinition {
    let that_giant = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    CardDefinition::sorcery(FIRE_GIANTS_FURY, "Fire Giant's Fury", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Giant").you_control(),
        )],
        Effect::seq(vec![
            pump_and_grant(0, 2, 2, Keyword::Trample),
            // Rule 603.7c: "it" is the target, fixed in the delayed trigger.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                    that_giant(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ))),
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::EventAmount),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            ),
        ]),
    )
}
