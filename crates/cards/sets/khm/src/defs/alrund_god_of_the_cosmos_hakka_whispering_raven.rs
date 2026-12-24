use crate::helpers::*;
use crate::ids::ALRUND_GOD_OF_THE_COSMOS_HAKKA_WHISPERING_RAVEN;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Alrund, God of the Cosmos: Alrund gets +1/+1 for each card in your hand and each foretold card you own in exile.
// At the beginning of your end step, choose a card type, then reveal the top two cards of your library. Put all cards of the chosen type revealed this way into your hand and the rest on the bottom of your library in any order.
// // Hakka, Whispering Raven: Flying
// Whenever Hakka deals combat damage to a player, return it to its owner's hand, then scry 2.
pub fn card() -> CardDefinition {
    let bonus = || {
        // The cards in hand plus the foretold cards (a minus of their
        // negation).
        Amount::Minus(
            Box::new(count(ObjectFilter::card_in_hand().you_control())),
            Box::new(Amount::Scaled(
                Box::new(count(
                    ObjectFilter::card_in_exile()
                        .you_own()
                        .with(Predicate::Foretold),
                )),
                -1,
            )),
        )
    };
    CardDefinition::creature(
        ALRUND_GOD_OF_THE_COSMOS_HAKKA_WHISPERING_RAVEN,
        "Alrund, God of the Cosmos",
        "{3}{U}{U}",
        &["God"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: bonus(),
        toughness: bonus(),
    }))
    .with_ability(
        // Rules 608.2d / 607.2d: the type is chosen as it resolves.
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardType,
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(2)),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(2),
                    filter: ObjectFilter::card_in_library().chosen_card_type(),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            ]),
        )
        .with_text("At the beginning of your end step, choose a card type, then reveal the top two cards of your library. Put all cards of the chosen type revealed this way into your hand and the rest on the bottom of your library in any order."),
    )
    .with_modal_back_face(
        CardDefinition::creature(
            ALRUND_GOD_OF_THE_COSMOS_HAKKA_WHISPERING_RAVEN,
            "Hakka, Whispering Raven",
            "{1}{U}",
            &["Bird"],
            2,
            3,
        )
        .legendary()
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::This),
                    Effect::scry(2),
                ]),
            )
            .with_text("Whenever Hakka deals combat damage to a player, return it to its owner's hand, then scry 2."),
        ),
    )
}
