use crate::ids::NUCKLAVEE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nucklavee: When this creature enters, you may return target red sorcery card from your graveyard to your hand.
// When this creature enters, you may return target blue instant card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let returns = |card_type: CardType, color: Color| {
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(card_type)
                    .color(color),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
    };
    CardDefinition::creature(
        NUCKLAVEE,
        "Nucklavee",
        "{4}{U/R}{U/R}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        returns(CardType::Sorcery, Color::Red)
            .with_text("When this creature enters, you may return target red sorcery card from your graveyard to your hand."),
    )
    .with_ability(
        returns(CardType::Instant, Color::Blue)
            .with_text("When this creature enters, you may return target blue instant card from your graveyard to your hand."),
    )
}
