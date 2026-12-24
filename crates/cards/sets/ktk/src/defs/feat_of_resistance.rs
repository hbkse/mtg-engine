use crate::helpers::*;
use crate::ids::FEAT_OF_RESISTANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Feat of Resistance: Put a +1/+1 counter on target creature you control. It gains protection from the color of your choice until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything of that color.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEAT_OF_RESISTANCE, "Feat of Resistance", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            plus_counter(0),
            Effect::ChooseColor,
            // Rule 608.2d: the color chosen is fixed into the granted ability.
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
    )
}
