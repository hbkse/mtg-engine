use crate::helpers::*;
use crate::ids::RUMBLE_ARENA;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Rumble Arena: Vigilance
// When this land enters, scry 1. (Look at the top card of your library. You may put it on the bottom.)
// {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(RUMBLE_ARENA, "Rumble Arena")
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text("When this land enters, scry 1."),
        )
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
