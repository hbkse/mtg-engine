use crate::helpers::*;
use crate::ids::BRAVE_THE_ELEMENTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Brave the Elements: Choose a color. White creatures you control gain protection from the chosen color until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRAVE_THE_ELEMENTS, "Brave the Elements", "{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseColor,
            // Rules 608.2d / 611.2c: the chosen color is fixed into the
            // granted protection, which the creatures then have (702.16a).
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().color(Color::White)),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
    )
}
