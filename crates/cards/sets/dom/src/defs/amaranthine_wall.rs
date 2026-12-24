use crate::helpers::*;
use crate::ids::AMARANTHINE_WALL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Amaranthine Wall: Defender
// {2}: This creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMARANTHINE_WALL, "Amaranthine Wall", "{4}", &["Wall"], 0, 6)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            )
            .with_text("{2}: This creature gains indestructible until end of turn."),
        )
}
