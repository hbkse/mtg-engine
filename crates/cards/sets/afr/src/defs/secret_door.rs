use crate::helpers::*;
use crate::ids::SECRET_DOOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Secret Door: Defender
// {4}{U}: Venture into the dungeon. Activate only as a sorcery. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SECRET_DOOR, "Secret Door", "{U}", &["Wall"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(vec![mana("{4}{U}")], vec![], Effect::venture())
                .activate_only_as_sorcery()
                .with_text("{4}{U}: Venture into the dungeon. Activate only as a sorcery."),
        )
}
