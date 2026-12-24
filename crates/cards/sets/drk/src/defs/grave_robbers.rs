use crate::helpers::*;
use crate::ids::GRAVE_ROBBERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grave Robbers: {B}, {T}: Exile target artifact card from a graveyard. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVE_ROBBERS,
        "Grave Robbers",
        "{1}{B}{B}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::gain_life(2),
            ]),
        )
        .with_text("{B}, {T}: Exile target artifact card from a graveyard. You gain 2 life."),
    )
}
