use crate::helpers::*;
use crate::ids::NECROTIC_FUMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necrotic Fumes: As an additional cost to cast this spell, exile a creature you control.
// Exile target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NECROTIC_FUMES, "Necrotic Fumes", "{1}{B}{B}")
        .with_subtypes(&["Lesson"])
        .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_type(CardType::Planeswalker),
            )],
            Effect::exile(Objects::Target(0)),
        )
}
