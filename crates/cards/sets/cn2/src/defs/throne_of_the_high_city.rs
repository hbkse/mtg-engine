use crate::helpers::*;
use crate::ids::THRONE_OF_THE_HIGH_CITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Throne of the High City: {T}: Add {C}.
// {4}, {T}, Sacrifice this land: You become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::land(THRONE_OF_THE_HIGH_CITY, "Throne of the High City")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::become_monarch(PlayerRef::Controller),
            )
            .with_text("{4}, {T}, Sacrifice this land: You become the monarch."),
        )
}
