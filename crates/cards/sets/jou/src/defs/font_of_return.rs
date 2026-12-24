use crate::helpers::*;
use crate::ids::FONT_OF_RETURN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Font of Return: {3}{B}, Sacrifice this enchantment: Return up to three target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FONT_OF_RETURN, "Font of Return", "{1}{B}").with_ability(
        Ability::activated(
            vec![mana("{3}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(3))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("{3}{B}, Sacrifice this enchantment: Return up to three target creature cards from your graveyard to your hand."),
    )
}
