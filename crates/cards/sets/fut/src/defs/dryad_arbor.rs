use crate::ids::DRYAD_ARBOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::{Color, ManaType};

// Dryad Arbor: (This land isn't a spell, it's affected by summoning sickness, and it has "{T}: Add {G}.")
// A green color indicator (rule 204) and no mana cost; a land
// creature can only be played as a land (rule 300.2a).
pub fn card() -> CardDefinition {
    CardDefinition::land(DRYAD_ARBOR, "Dryad Arbor")
        .also_type(CardType::Creature)
        .with_subtypes(&["Forest", "Dryad"])
        .with_pt(1, 1)
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
