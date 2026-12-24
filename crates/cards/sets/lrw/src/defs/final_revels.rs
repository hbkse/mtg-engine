use crate::ids::FINAL_REVELS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Final Revels: Choose one —
// • All creatures get +2/+0 until end of turn.
// • All creatures get -0/-2 until end of turn.
pub fn card() -> CardDefinition {
    let all = || Objects::Matching(ObjectFilter::creature());
    CardDefinition::sorcery(FINAL_REVELS, "Final Revels", "{4}{B}").modal(vec![
        (
            vec![],
            Effect::Pump {
                what: all(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ),
        (
            vec![],
            Effect::Pump {
                what: all(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(-2),
            },
        ),
    ])
}
