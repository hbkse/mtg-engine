use crate::helpers::*;
use crate::ids::BATHE_IN_LIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Bathe in Light: Radiance — Choose a color. Target creature and each other creature that shares a color with it gain protection from the chosen color until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATHE_IN_LIGHT, "Bathe in Light", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::gain_ability(
                Objects::Matching(radiance(ObjectFilter::creature())),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
    )
}
