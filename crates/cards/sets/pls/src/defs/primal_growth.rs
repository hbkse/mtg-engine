use crate::ids::PRIMAL_GROWTH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Primal Growth: Kicker—Sacrifice a creature. (You may sacrifice a creature in addition to any other costs as you cast this spell.)
// Search your library for a basic land card, put that card onto the battlefield, then shuffle. If this spell was kicked, instead search your library for up to two basic land cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let search = |n| {
        Effect::search_library(
            ObjectFilter::basic_land_card_in_library(),
            n,
            CardDestination::Battlefield,
        )
    };
    CardDefinition::sorcery(PRIMAL_GROWTH, "Primal Growth", "{2}{G}")
        .with_ability(Ability::kicker_with(vec![Cost::SacrificeMatching(
            ObjectFilter::creature().you_control(),
        )]))
        .spell(
            vec![],
            Effect::if_else(Condition::Kicked, search(2), search(1)),
        )
}
