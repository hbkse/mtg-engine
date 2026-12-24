use crate::helpers::*;
use crate::ids::NISSAS_EXPEDITION;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Nissa's Expedition: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NISSAS_EXPEDITION, "Nissa's Expedition", "{4}{G}")
        .with_keywords(&[Convoke])
        .spell(
            vec![],
            search_basic_lands(2, CardDestination::BattlefieldTapped),
        )
}
