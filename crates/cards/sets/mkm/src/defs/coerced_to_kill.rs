use crate::helpers::*;
use crate::ids::COERCED_TO_KILL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Coerced to Kill: Enchant creature
// You control enchanted creature.
// Enchanted creature has base power and toughness 1/1, has deathtouch, and is an Assassin in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COERCED_TO_KILL,
        "Coerced to Kill",
        "{3}{U}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(becomes(CharacteristicChanges {
        set_base_pt: Some((1, 1)),
        add_subtypes: vec!["Assassin".to_string()],
        ..Default::default()
    }))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Deathtouch,
    ))
}
