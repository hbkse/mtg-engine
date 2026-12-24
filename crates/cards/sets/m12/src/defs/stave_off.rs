use crate::ids::STAVE_OFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Stave Off: Target creature gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STAVE_OFF, "Stave Off", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ChooseColor,
            // Rules 608.2d / 611.2c: the chosen color is fixed into the
            // granted protection (702.16a).
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
    )
}
