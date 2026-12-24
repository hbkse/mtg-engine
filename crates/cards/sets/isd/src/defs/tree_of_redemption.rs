use crate::ids::TREE_OF_REDEMPTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tree of Redemption: Defender
// {T}: Exchange your life total with this creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREE_OF_REDEMPTION,
        "Tree of Redemption",
        "{3}{G}",
        &["Plant"],
        0,
        13,
    )
    .with_keywords(&[mtg_engine_core::ability::Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mtg_engine_core::ability::Cost::Tap],
            vec![],
            Effect::ExchangeLifeWithPowerToughness {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                what: Objects::This,
                toughness: true,
            },
        )
        .with_text("{T}: Exchange your life total with this creature's toughness."),
    )
}
