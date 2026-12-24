use crate::ids::FUMAROLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fumarole: As an additional cost to cast this spell, pay 3 life.
// Destroy target creature and target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FUMAROLE, "Fumarole", "{3}{B}{R}")
        .with_ability(Ability::AdditionalCost(Cost::PayLife(3)))
        .spell(
            vec![
                TargetSpec::creature(),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .separate_word(),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
}
