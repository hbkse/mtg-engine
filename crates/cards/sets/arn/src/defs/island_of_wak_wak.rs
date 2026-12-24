use crate::ids::ISLAND_OF_WAK_WAK;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Island of Wak-Wak: {T}: Target creature with flying has base power 0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(ISLAND_OF_WAK_WAK, "Island of Wak-Wak").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::SetBasePowerToughness {
                what: Objects::Target(0),
                power: Some(Amount::Fixed(0)),
                toughness: None,
                until_end_of_turn: true,
            },
        )
        .with_text("{T}: Target creature with flying has base power 0 until end of turn."),
    )
}
