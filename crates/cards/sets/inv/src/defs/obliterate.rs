use crate::ids::OBLITERATE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Obliterate: This spell can't be countered.
// Destroy all artifacts, creatures, and lands. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OBLITERATE, "Obliterate", "{6}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![],
            Effect::destroy_no_regeneration(Objects::Matching(
                ObjectFilter::permanent().any_type(&[Artifact, Creature, Land]),
            )),
        )
}
