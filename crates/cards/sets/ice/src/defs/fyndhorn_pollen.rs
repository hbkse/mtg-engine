use crate::helpers::*;
use crate::ids::FYNDHORN_POLLEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fyndhorn Pollen: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// All creatures get -1/-0.
// {1}{G}: All creatures get -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FYNDHORN_POLLEN, "Fyndhorn Pollen", "{2}{G}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(Ability::anthem(ObjectFilter::creature(), -1, 0))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![],
                Effect::pump(Objects::Matching(ObjectFilter::creature()), -1, 0),
            )
            .with_text("{1}{G}: All creatures get -1/-0 until end of turn."),
        )
}
