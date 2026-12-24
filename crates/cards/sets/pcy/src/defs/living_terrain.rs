use crate::helpers::*;
use crate::ids::LIVING_TERRAIN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Living Terrain: Enchant land
// Enchanted land is a 5/6 green Treefolk creature that's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LIVING_TERRAIN,
        "Living Terrain",
        "{2}{G}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![CardType::Creature],
        add_subtypes: strings(&["Treefolk"]),
        set_colors: Some(vec![Color::Green]),
        set_base_pt: Some((5, 6)),
        ..Default::default()
    }))
}
