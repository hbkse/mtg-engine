use crate::helpers::*;
use crate::ids::DESERTED_TEMPLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Deserted Temple: {T}: Add {C}.
// {1}, {T}: Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::land(DESERTED_TEMPLE, "Deserted Temple")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![target_land()],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Untap target land."),
        )
}
