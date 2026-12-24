use crate::helpers::*;
use crate::ids::AWAKEN_THE_ANCIENT;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Awaken the Ancient: Enchant Mountain
// Enchanted Mountain is a 7/7 red Giant creature with haste. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AWAKEN_THE_ANCIENT,
        "Awaken the Ancient",
        "{1}{R}{R}{R}",
        ObjectFilter::permanent().subtype("Mountain"),
    )
    // Rule 205.1b: it becomes a creature in addition to being a land, and
    // a Giant in addition to being a Mountain.
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![Creature],
        add_subtypes: strings(&["Giant"]),
        set_colors: Some(vec![Color::Red]),
        set_base_pt: Some((7, 7)),
        add_abilities: vec![Ability::Keyword(Haste)],
        ..Default::default()
    }))
}
