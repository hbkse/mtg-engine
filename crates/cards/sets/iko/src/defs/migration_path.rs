use crate::ids::MIGRATION_PATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Migration Path: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIGRATION_PATH, "Migration Path", "{3}{G}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                2,
                CardDestination::BattlefieldTapped,
            ),
        )
}
