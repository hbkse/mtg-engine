use crate::helpers::*;
use crate::ids::KROSAN_VERGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Krosan Verge: This land enters tapped.
// {T}: Add {C}.
// {2}, {T}, Sacrifice this land: Search your library for a Forest card and a Plains card, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(KROSAN_VERGE, "Krosan Verge")
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis], vec![], Effect::search_library_for_each(vec![ObjectFilter::card_in_library().subtype("Forest"), ObjectFilter::card_in_library().subtype("Plains")], CardDestination::BattlefieldTapped)).with_text("{2}, {T}, Sacrifice this land: Search your library for a Forest card and a Plains card, put them onto the battlefield tapped, then shuffle."))
}
