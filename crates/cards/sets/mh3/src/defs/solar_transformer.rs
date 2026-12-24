use crate::helpers::*;
use crate::ids::SOLAR_TRANSFORMER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType::Colorless;

// Solar Transformer: This artifact enters tapped.
// When this artifact enters, you get {E}{E}{E} (three energy counters).
// {T}: Add {C}.
// {T}, Pay {E}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOLAR_TRANSFORMER, "Solar Transformer", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
                .with_text("When this artifact enters, you get {E}{E}{E} (three energy counters)."),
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
