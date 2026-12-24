use crate::helpers::*;
use crate::ids::SORAMARO_FIRST_TO_DREAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Soramaro, First to Dream: Flying
// Soramaro's power and toughness are each equal to the number of cards in your hand.
// {4}, Return a land you control to its owner's hand: Draw a card.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You));
    CardDefinition::creature(
        SORAMARO_FIRST_TO_DREAM,
        "Soramaro, First to Dream",
        "{4}{U}{U}",
        &["Spirit"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![
                mana("{4}"),
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{4}, Return a land you control to its owner's hand: Draw a card."),
    )
}
