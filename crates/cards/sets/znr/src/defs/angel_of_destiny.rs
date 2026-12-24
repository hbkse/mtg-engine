use crate::helpers::*;
use crate::ids::ANGEL_OF_DESTINY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Angel of Destiny: Flying, double strike
// Whenever a creature you control deals combat damage to a player, you and that player each gain that much life.
// At the beginning of your end step, if you have at least 15 life more than your starting life total, each player this creature attacked this turn loses the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_DESTINY,
        "Angel of Destiny",
        "{3}{W}{W}",
        &["Angel", "Cleric"],
        2,
        6,
    )
    .with_keywords(&[Flying, DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            // Ruling: if that player is you, you gain twice that much as
            // one life-gaining event (rule 119.9).
            Effect::GainLifeEach {
                players: vec![PlayerRef::Controller, PlayerRef::Triggering],
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever a creature you control deals combat damage to a player, you and that player each gain that much life."),
    )
    // Rules 603.4 / 508.1b: an intervening "if"; each player it was
    // declared attacking this turn.
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    Box::new(Amount::StartingLife),
                ),
                n: 15,
            },
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::If {
                    condition: Condition::Happened {
                        event: EventFilter::new(EventKind::Attacked)
                            .with(EventPredicate::Object(ObjectFilter::attached_self()))
                            .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
                        window: Window::ThisTurn,
                    },
                    then: Box::new(Effect::LoseGame {
                        player: PlayerRef::ThatPlayer,
                    }),
                    otherwise: None,
                }),
            },
        )
        .with_text("At the beginning of your end step, if you have at least 15 life more than your starting life total, each player this creature attacked this turn loses the game."),
    )
}
