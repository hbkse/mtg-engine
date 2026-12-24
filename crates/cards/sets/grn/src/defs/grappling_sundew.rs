use crate::helpers::*;
use crate::ids::GRAPPLING_SUNDEW;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Grappling Sundew: Defender, reach
// {4}{G}: This creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAPPLING_SUNDEW,
        "Grappling Sundew",
        "{1}{G}",
        &["Plant"],
        0,
        4,
    )
    .with_keywords(&[Defender, Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Indestructible),
        )
        .with_text("{4}{G}: This creature gains indestructible until end of turn."),
    )
}
