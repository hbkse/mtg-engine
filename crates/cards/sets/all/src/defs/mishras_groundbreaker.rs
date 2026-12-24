use crate::ids::MISHRAS_GROUNDBREAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mishra's Groundbreaker: {T}, Sacrifice this artifact: Target land becomes a 3/3 artifact creature that's still a land. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MISHRAS_GROUNDBREAKER,"Mishra's Groundbreaker","{4}")
.with_ability(
// Rule 611.2a: no duration.
Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))], Effect::Continuous { what: Objects::Target(0), kind: ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Artifact, CardType::Creature], set_base_pt: Some((3, 3)), ..Default::default() }), until_end_of_turn: false }).with_text("{T}, Sacrifice this artifact: Target land becomes a 3/3 artifact creature that's still a land."))
}
