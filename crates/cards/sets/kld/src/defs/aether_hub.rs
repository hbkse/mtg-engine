use crate::helpers::*;
use crate::ids::AETHER_HUB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType::Colorless;

// Aether Hub: When this land enters, you get {E} (an energy counter).
// {T}: Add {C}.
// {T}, Pay {E}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(AETHER_HUB, "Aether Hub")
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 1))
                .with_text("When this land enters, you get {E} (an energy counter)."),
        )
        .with_ability(Ability::tap_for_mana(Colorless))
        // Rule 107.14: the energy is paid as the mana ability is activated.
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayEnergy(1)],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
