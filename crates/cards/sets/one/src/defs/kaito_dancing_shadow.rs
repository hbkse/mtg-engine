use crate::helpers::*;
use crate::ids::KAITO_DANCING_SHADOW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaito, Dancing Shadow: Whenever one or more creatures you control deal combat damage to a player, you may return one of them to its owner's hand. If you do, you may activate loyalty abilities of Kaito twice this turn rather than only once.
// +1: Up to one target creature can't attack or block until your next turn.
// 0: Draw a card.
// −2: Create a 2/2 colorless Drone artifact creature token with deathtouch and "When this token leaves the battlefield, each opponent loses 2 life and you gain 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KAITO_DANCING_SHADOW,
        "Kaito, Dancing Shadow",
        "{2}{U}{B}",
        "Kaito",
        3,
    )
    .legendary()
    .with_ability(
        // Rules 510.2 / 603.2c: the player was dealt the damage by those
        // creatures at once (`RecipientDealtDamage`); the sources matching
        // the pattern are `Objects::named("them")` ("one of them").
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .source(creatures_you_control())
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                // "Them": the creatures that dealt the damage.
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::creature().among(Objects::named("them")),
                            1,
                        )
                        .named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")).named("returned"),
                        // "If you do": a creature was returned. Rule 606.3's
                        // exception: twice rather than once, not additive
                        // (ruling).
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("returned"),
                                n: 1,
                            },
                            Effect::rule_about(Objects::This, |it| StaticAbility::LoyaltyActivationsEachTurn { filter: it, times: 2 }),
                        ),
                    ])),
                },
            ]),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, you may return one of them to its owner's hand. If you do, you may activate loyalty abilities of Kaito twice this turn rather than only once."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                Objects::Target(0),
                Restriction::CantAttackOrBlock,
            ))),
        )
        .with_text("+1: Up to one target creature can't attack or block until your next turn."),
    )
    .with_ability(Ability::loyalty(0, vec![], Effect::draw(1)).with_text("0: Draw a card."))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("one", token_ids::DRONE_2_2_COLORLESS), 1),
        )
        .with_text("−2: Create a 2/2 colorless Drone artifact creature token with deathtouch and \"When this token leaves the battlefield, each opponent loses 2 life and you gain 2 life.\""),
    )
}
