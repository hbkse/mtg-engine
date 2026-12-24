use crate::helpers::*;
use crate::ids::SURVEILLANCE_ROOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Surveillance Room: When this land enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(SURVEILLANCE_ROOM, "Surveillance Room")
        .with_ability(
            Ability::when_enters(Effect::surveil(1)).with_text("When this land enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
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
