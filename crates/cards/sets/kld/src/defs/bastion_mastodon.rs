use crate::helpers::*;
use crate::ids::BASTION_MASTODON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Bastion Mastodon: {W}: This creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASTION_MASTODON,
        "Bastion Mastodon",
        "{5}",
        &["Elephant"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("{W}: This creature gains vigilance until end of turn."),
    )
}
