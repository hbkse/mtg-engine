use crate::ids::VICIOUS_RIVALRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vicious Rivalry: As an additional cost to cast this spell, pay X life.
// Destroy all artifacts and creatures with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VICIOUS_RIVALRY, "Vicious Rivalry", "{2}{B}{G}")
        .with_ability(Ability::AdditionalCost(Cost::PayXLife))
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .any_type(&[Artifact, Creature])
                    .max_mana_value_amount(Amount::X),
            )),
        )
}
