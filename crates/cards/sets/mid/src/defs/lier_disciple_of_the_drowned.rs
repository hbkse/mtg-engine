use crate::helpers::*;
use crate::ids::LIER_DISCIPLE_OF_THE_DROWNED;
use mtg_engine_core::ability::{Ability, KeywordCost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lier, Disciple of the Drowned: Spells can't be countered.
// Each instant and sorcery card in your graveyard has flashback. The flashback cost is equal to that card's mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIER_DISCIPLE_OF_THE_DROWNED,
        "Lier, Disciple of the Drowned",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell(),
    )))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: instant_or_sorcery_in_your_graveyard(),
        ability: Box::new(Ability::Flashback(KeywordCost::ItsManaCost)),
    }))
}
