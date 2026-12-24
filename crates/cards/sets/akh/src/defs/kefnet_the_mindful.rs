use crate::helpers::*;
use crate::ids::KEFNET_THE_MINDFUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kefnet the Mindful: Flying, indestructible
// Kefnet can't attack or block unless you have seven or more cards in hand.
// {3}{U}: Draw a card, then you may return a land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEFNET_THE_MINDFUL,
        "Kefnet the Mindful",
        "{2}{U}",
        &["God"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Indestructible])
    .with_ability(self_static(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().you_own()),
            n: 7,
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                            1,
                        )
                        .named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                },
            ]),
        )
        .with_text(
            "{3}{U}: Draw a card, then you may return a land you control to its owner's hand.",
        ),
    )
}
