use crate::helpers::*;
use crate::ids::NINE_RINGED_BO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Nine-Ringed Bo: {T}: This artifact deals 1 damage to target Spirit creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NINE_RINGED_BO, "Nine-Ringed Bo", "{3}")
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().subtype("Spirit"))], Effect::seq(vec![Effect::damage(1, 0), exile_instead_of_dying(Objects::Target(0))])).with_text("{T}: This artifact deals 1 damage to target Spirit creature. If that creature would die this turn, exile it instead."))
}
