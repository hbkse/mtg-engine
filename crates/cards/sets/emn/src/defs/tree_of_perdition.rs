use crate::ids::TREE_OF_PERDITION;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tree of Perdition: Defender
// {T}: Exchange target opponent's life total with this creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREE_OF_PERDITION,
        "Tree of Perdition",
        "{3}{B}",
        &["Plant"],
        0,
        13,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::ExchangeLifeWithPowerToughness {
                player: PlayerRef::Target(0),
                what: Objects::This,
                toughness: true,
            },
        )
        .with_text("{T}: Exchange target opponent's life total with this creature's toughness."),
    )
}
