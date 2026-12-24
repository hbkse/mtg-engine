use crate::helpers::*;
use crate::ids::RAPPELLING_SCOUTS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rappelling Scouts: Flying
// {2}{W}: This creature gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAPPELLING_SCOUTS, "Rappelling Scouts", "{2}{W}{W}", &["Human", "Rebel", "Scout"], 1, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the chosen color is fixed into the
                // granted protection (702.16a).
                Effect::gain_ability(
                    Objects::This,
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
        .with_text("{2}{W}: This creature gains protection from the color of your choice until end of turn."))
}
