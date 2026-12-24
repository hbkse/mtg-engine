use crate::ids::NEUTRALIZE_THE_GUARDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Neutralize the Guards: Creatures target opponent controls get -1/-1 until end of turn. Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEUTRALIZE_THE_GUARDS, "Neutralize the Guards", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
            Effect::surveil(2),
        ]),
    )
}
