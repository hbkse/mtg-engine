use crate::helpers::*;
use crate::ids::RUINOUS_RAMPAGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ruinous Rampage: Choose one —
// • Ruinous Rampage deals 3 damage to each opponent.
// • Exile all artifacts with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUINOUS_RAMPAGE, "Ruinous Rampage", "{1}{R}{R}").modal(vec![
        (vec![], damage_each_opponent(3)),
        (
            vec![],
            Effect::exile(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .max_mana_value(3),
            )),
        ),
    ])
}
