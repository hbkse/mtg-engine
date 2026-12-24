use crate::helpers::*;
use crate::ids::SHADOWS_VERDICT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shadows' Verdict: Exile all creatures and planeswalkers with mana value 3 or less from the battlefield and all creature and planeswalker cards with mana value 3 or less from all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHADOWS_VERDICT, "Shadows' Verdict", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                creature_or_planeswalker().max_mana_value(3),
            )),
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Creature, CardType::Planeswalker])
                    .max_mana_value(3),
            )),
        ]),
    )
}
