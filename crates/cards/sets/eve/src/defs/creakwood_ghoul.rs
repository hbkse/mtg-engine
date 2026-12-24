use crate::helpers::*;
use crate::ids::CREAKWOOD_GHOUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Creakwood Ghoul: {B/G}{B/G}: Exile target card from a graveyard. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CREAKWOOD_GHOUL,
        "Creakwood Ghoul",
        "{4}{B}",
        &["Plant", "Zombie"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B/G}{B/G}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::gain_life(1),
            ]),
        )
        .with_text("{B/G}{B/G}: Exile target card from a graveyard. You gain 1 life."),
    )
}
