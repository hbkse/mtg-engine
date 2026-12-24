use crate::helpers::*;
use crate::ids::WITHERING_CURSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Withering Curse: All creatures get -2/-2 until end of turn.
// Infusion — If you gained life this turn, destroy all creatures instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WITHERING_CURSE, "Withering Curse", "{1}{B}{B}").spell(
        vec![],
        // Rule 614.15: "instead" replaces the first instruction as the
        // spell resolves.
        Effect::if_else(
            gained_life_this_turn(),
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ),
    )
}
