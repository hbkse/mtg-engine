use crate::helpers::*;
use crate::ids::BONE_SHAMAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bone Shaman: {B}: Until end of turn, this creature gains "Creatures dealt damage by this creature this turn can't be regenerated this turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(BONE_SHAMAN,"Bone Shaman","{2}{R}{R}",&["Giant","Shaman"],3,3)
.with_ability(Ability::activated(vec![mana("{B}")], vec![], Effect::gain_ability(Objects::This, Ability::Static(StaticAbility::Restriction { filter: ObjectFilter::creature().damaged_by_source(), restriction: Restriction::CantBeRegenerated }))).with_text("{B}: Until end of turn, this creature gains \"Creatures dealt damage by this creature this turn can't be regenerated this turn.\""))
}
