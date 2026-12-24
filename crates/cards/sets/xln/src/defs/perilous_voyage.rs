use crate::helpers::*;
use crate::ids::PERILOUS_VOYAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Perilous Voyage: Return target nonland permanent you don't control to its owner's hand. If its mana value was 2 or less, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERILOUS_VOYAGE, "Perilous Voyage", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent().opponent_controls())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            // Rule 608.2h: its mana value as it last existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(2),
                },
                Effect::scry(2),
            ),
        ]),
    )
}
