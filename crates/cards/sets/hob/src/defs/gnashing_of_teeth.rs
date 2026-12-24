use crate::helpers::*;
use crate::ids::GNASHING_OF_TEETH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gnashing of Teeth: Choose one —
// • Target creature gets -5/-5 until end of turn. If that creature would die this turn, exile it instead.
// • Creatures target player controls get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GNASHING_OF_TEETH, "Gnashing of Teeth", "{1}{B}{B}").modal(vec![
        (
            vec![TargetSpec::creature()],
            // Rule 614.1a: "exile it instead", in place before state-based
            // actions see the -5/-5.
            Effect::seq(vec![Effect::pump(0, -5, -5), exile_instead_of_dying(0)]),
        ),
        (
            vec![TargetSpec::player()],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        ),
    ])
}
