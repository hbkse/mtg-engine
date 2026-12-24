use crate::helpers::*;
use crate::ids::HIDDEN_NECROPOLIS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Hidden Necropolis: This land enters tapped.
// {T}: Add {B}.
// {4}{B}, {T}, Sacrifice this land: Discover 4. Activate only as a sorcery. (Exile cards from the top of your library until you exile a nonland card with mana value 4 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::land(HIDDEN_NECROPOLIS, "Hidden Necropolis")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{4}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::discover(PlayerRef::Controller, Amount::Fixed(4)),
            )
            .with_text("{4}{B}, {T}, Sacrifice this land: Discover 4. Activate only as a sorcery."),
        )
}
