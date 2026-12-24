use crate::helpers::*;
use crate::ids::DILIGENT_FARMHAND;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Diligent Farmhand: {1}{G}, Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
// If this card is in a graveyard, effects from spells named Muscle Burst count it as a card named Muscle Burst.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DILIGENT_FARMHAND, "Diligent Farmhand", "{G}", &["Human", "Druid"], 1, 1)
    .with_ability(Ability::activated(vec![mana("{1}{G}"), Cost::SacrificeThis], vec![], search_basic_lands(1, CardDestination::BattlefieldTapped)).with_text("{1}{G}, Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."))
    .with_ability(Ability::Static(StaticAbility::CountedAsNamed { name: "Muscle Burst".into() }))
}
