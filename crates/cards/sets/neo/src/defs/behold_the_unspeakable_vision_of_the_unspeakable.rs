use crate::helpers::*;
use crate::ids::BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Behold the Unspeakable: (As this Saga enters and after your draw step, add a lore counter.)
// I — Creatures you don't control get -2/-0 until your next turn.
// II — If you have one or fewer cards in hand, draw four cards. Otherwise, scry 2, then draw two cards.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Vision of the Unspeakable: Flying, trample
// This creature gets +1/+1 for each card in your hand.
pub fn card() -> CardDefinition {
    let cards_in_hand = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::saga(
        BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE,
        "Behold the Unspeakable",
        "{3}{U}{U}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            // Rule 611.2c: the creatures on the battlefield as it resolves.
            Effect::UntilYourNextTurn(Box::new(pump_all(opponents_creatures(), Amount::Fixed(-2)))),
        )
        .with_text("I — Creatures you don't control get -2/-0 until your next turn."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::if_else(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: cards_in_hand(),
                    n: 2,
                })),
                Effect::draw(4),
                Effect::seq(vec![Effect::scry(2), Effect::draw(2)]),
            ),
        )
        .with_text("II — If you have one or fewer cards in hand, draw four cards. Otherwise, scry 2, then draw two cards."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            BEHOLD_THE_UNSPEAKABLE_VISION_OF_THE_UNSPEAKABLE,
            "Vision of the Unspeakable",
            "",
            &["Spirit"],
            0,
            0,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: cards_in_hand(),
            toughness: cards_in_hand(),
        })),
    )
}
