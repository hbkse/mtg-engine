use crate::helpers::*;
use crate::ids::COLOSSAL_SKYTURTLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Colossal Skyturtle: Flying, ward {2}
// Channel — {2}{G}, Discard this card: Return target card from your graveyard to your hand.
// Channel — {1}{U}, Discard this card: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSAL_SKYTURTLE,
        "Colossal Skyturtle",
        "{4}{G}{G}{U}",
        &["Turtle"],
        6,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::DiscardThis],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Channel — {2}{G}, Discard this card: Return target card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::DiscardThis],
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Channel — {1}{U}, Discard this card: Return target creature to its owner's hand."),
    )
}
