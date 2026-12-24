use crate::helpers::*;
use crate::ids::CRUMBLING_VESTIGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Crumbling Vestige: This land enters tapped.
// When this land enters, add one mana of any color.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRUMBLING_VESTIGE, "Crumbling Vestige")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }))
            .with_text("When this land enters, add one mana of any color."),
        )
        .with_ability(Ability::tap_for_mana(Colorless))
}
