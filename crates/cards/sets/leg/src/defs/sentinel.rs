use crate::helpers::*;
use crate::ids::SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sentinel: {0}: This creature's base toughness becomes equal to 1 plus the power of target creature blocking or blocked by this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SENTINEL, "Sentinel", "{4}", &["Shapeshifter"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{0}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().in_combat_with_source(),
                )],
                Effect::SetBasePowerToughness {
                    what: Objects::This,
                    power: None,
                    toughness: Some(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        }),
                        1,
                    )),
                    until_end_of_turn: false,
                },
            )
            .with_text("{0}: This creature's base toughness becomes equal to 1 plus the power of target creature blocking or blocked by this creature."),
        )
}
