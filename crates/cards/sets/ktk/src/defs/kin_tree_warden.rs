use crate::helpers::*;
use crate::ids::KIN_TREE_WARDEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kin-Tree Warden: {2}: Regenerate this creature.
// Morph {G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIN_TREE_WARDEN,
        "Kin-Tree Warden",
        "{G}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{2}: Regenerate this creature."),
    )
    .with_ability(Ability::morph("{G}"))
}
