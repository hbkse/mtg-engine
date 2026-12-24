use crate::helpers::*;
use crate::ids::THE_GREY_HAVENS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// The Grey Havens: When The Grey Havens enters, scry 1.
// {T}: Add {C}.
// {T}: Add one mana of any color among legendary creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(THE_GREY_HAVENS, "The Grey Havens")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text("When The Grey Havens enters, scry 1."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::any_combination_of_colors_of(
                Amount::Fixed(1),
                creature_card_in_your_graveyard().supertype(Supertype::Legendary),
            ),
        )))
}
