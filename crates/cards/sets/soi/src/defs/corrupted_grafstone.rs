use crate::helpers::*;
use crate::ids::CORRUPTED_GRAFSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Corrupted Grafstone: This artifact enters tapped.
// {T}: Choose a color of a card in your graveyard. Add one mana of that color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CORRUPTED_GRAFSTONE, "Corrupted Grafstone", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(1),
                options: all_colors().to_vec(),
                colors_of: Some(ObjectFilter::card_in_graveyard().you_own()),
            }),
        ))
}
