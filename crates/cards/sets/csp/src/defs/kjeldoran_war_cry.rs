use crate::helpers::*;
use crate::ids::KJELDORAN_WAR_CRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kjeldoran War Cry: Creatures you control get +X/+X until end of turn, where X is 1 plus the number of cards named Kjeldoran War Cry in all graveyards.
pub fn card() -> CardDefinition {
    // Counted as it resolves (this spell is still on the stack).
    let x = || {
        Amount::Plus(
            Box::new(count(
                ObjectFilter::card_in_graveyard().named("Kjeldoran War Cry"),
            )),
            1,
        )
    };
    CardDefinition::instant(KJELDORAN_WAR_CRY, "Kjeldoran War Cry", "{1}{W}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(creatures_you_control()),
            power: x(),
            toughness: x(),
        },
    )
}
