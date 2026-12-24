use crate::ids::GODS_WILLING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Gods Willing: Target creature you control gains protection from the color of your choice until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything of that color.)
// Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GODS_WILLING, "Gods Willing", "{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::ChooseColor,
            // Rules 608.2d / 611.2c: the chosen color is fixed into the
            // granted protection (702.16a).
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
            Effect::scry(1),
        ]),
    )
}
