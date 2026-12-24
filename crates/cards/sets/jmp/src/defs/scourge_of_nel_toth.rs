use crate::helpers::*;
use crate::ids::SCOURGE_OF_NEL_TOTH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Scourge of Nel Toth: Flying
// You may cast this creature from your graveyard by paying {B}{B} and sacrificing two creatures rather than paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_OF_NEL_TOTH,
        "Scourge of Nel Toth",
        "{5}{B}{B}",
        &["Zombie", "Dragon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 601.3: cast from the graveyard, only with the alternative
    // cost (118.9).
    .with_ability(Ability::CastFromGraveyardUsing(AlternativeCost::Printed))
    .with_ability(Ability::AlternativeCost {
        cost: cost("{B}{B}"),
        condition: Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_graveyard(),
        }),
        additional: vec![Cost::sacrifice_permanents(
            ObjectFilter::creature(),
            2,
            vec![],
        )],
        spend_only_mana_from: None,
    })
}
