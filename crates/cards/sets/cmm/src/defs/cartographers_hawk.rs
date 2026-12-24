use crate::helpers::*;
use crate::ids::CARTOGRAPHERS_HAWK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cartographer's Hawk: Flying
// When this creature deals combat damage to a player who controls more lands than you, return it to its owner's hand. If you do, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(CARTOGRAPHERS_HAWK, "Cartographer's Hawk", "{1}{W}", &["Bird"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                // "A player who controls more lands than you" is part of the
                // event, judged only as the damage is dealt (rule 603.2);
                // you never control more lands than yourself, so that player
                // is an opponent.
                Trigger::deals_damage(
                    ObjectFilter::attached_self().amount_for_it_at_least(
                        Amount::Minus(
                            Box::new(count(lands().opponent_controls())),
                            Box::new(count(lands().you_control())),
                        ),
                        1,
                    ),
                    Some(true),
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::seq(vec![
                    // Rule 400.7: only from the battlefield.
                    Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self()))
                        .named("returned"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("returned"),
                            n: 1,
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::search_library(
                                ObjectFilter::card_in_library().subtype("Plains"),
                                1,
                                CardDestination::BattlefieldTapped,
                            )),
                        },
                    ),
                ]),
            )
            .with_text("When this creature deals combat damage to a player who controls more lands than you, return it to its owner's hand. If you do, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle."),
        )
}
