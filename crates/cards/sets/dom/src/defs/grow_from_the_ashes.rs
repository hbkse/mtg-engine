use crate::ids::GROW_FROM_THE_ASHES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Grow from the Ashes: Kicker {2}. Search your library for a basic land card, put it onto the battlefield, then shuffle. If this spell was kicked, instead search your library for two basic land cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GROW_FROM_THE_ASHES, "Grow from the Ashes", "{2}{G}")
        .with_ability(Ability::kicker("{2}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::Kicked,
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    2,
                    CardDestination::Battlefield,
                ),
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    1,
                    CardDestination::Battlefield,
                ),
            ),
        )
}
