use crate::helpers::*;
use crate::ids::THE_LAST_RONIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Last Ronin: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy all creatures.
// II — Mill four cards. When you do, return target creature card from your graveyard to your hand.
// III — Whenever a creature you control attacks alone this turn, put three +1/+1 counters on it. It gains trample, lifelink, and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_LAST_RONIN, "The Last Ronin", "{4}{B}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            )
            .with_text("I — Destroy all creatures."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: 4.into(),
                    }.named("milled"),
                    // Rule 603.12: a reflexive trigger, only if cards were milled.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("milled"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                            effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                        },
                    ),
                ]),
            )
            .with_text("II — Mill four cards. When you do, return target creature card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks_alone(
                        creatures_you_control(),
                    ))),
                    // Rule 603.7c.
                    Effect::seq(vec![
                        put_counters(Objects::Triggering, CounterKind::PlusOnePlusOne, 3),
                        Effect::gain_keyword(Objects::Triggering, Keyword::Trample),
                        Effect::gain_keyword(Objects::Triggering, Keyword::Lifelink),
                        Effect::gain_keyword(Objects::Triggering, Keyword::Indestructible),
                    ]),
                ),
            )
            .with_text("III — Whenever a creature you control attacks alone this turn, put three +1/+1 counters on it. It gains trample, lifelink, and indestructible until end of turn."),
        )
}
