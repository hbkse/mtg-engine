use crate::helpers::*;
use crate::ids::SYGG_RIVER_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sygg, River Guide: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// {1}{W}: Target Merfolk you control gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYGG_RIVER_GUIDE,
        "Sygg, River Guide",
        "{W}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            // Rule 109.2: any Merfolk permanent you control.
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Merfolk").you_control(),
            )],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the chosen color is fixed into the protection.
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
        .with_text("{1}{W}: Target Merfolk you control gains protection from the color of your choice until end of turn."),
    )
}
