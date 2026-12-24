use crate::ids::ENDEMIC_PLAGUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Endemic Plague: As an additional cost to cast this spell, sacrifice a creature.
// Destroy all creatures that share a creature type with the sacrificed creature. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENDEMIC_PLAGUE, "Endemic Plague", "{3}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![],
            Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature().shares(
                SharedQuality::CreatureType,
                ObjectFilter::permanent().among(Objects::PaidForCost),
            ))),
        )
}
