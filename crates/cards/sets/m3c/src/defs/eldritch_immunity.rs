use crate::helpers::*;
use crate::ids::ELDRITCH_IMMUNITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Eldritch Immunity: Target creature you control gains protection from each color until end of turn.
// Overload {4}{C} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    // Rule 702.16h: protection from each color is one protection per color.
    let protects = |what: Objects| {
        Effect::seq(
            Color::ALL
                .iter()
                .map(|c| Effect::gain_ability(what.clone(), protection_from(*c)))
                .collect(),
        )
    };
    CardDefinition::instant(ELDRITCH_IMMUNITY, "Eldritch Immunity", "{C}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Eldrazi"])
        .spell(
            vec![TargetSpec::creature().you_control()],
            protects(Objects::Target(0)),
        )
        .with_overload(
            "{4}{C}",
            protects(Objects::Matching(creatures_you_control())),
        )
}
