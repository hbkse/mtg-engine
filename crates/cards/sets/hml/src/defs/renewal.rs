use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::RENEWAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Renewal: As an additional cost to cast this spell, sacrifice a land.
// Search your library for a basic land card, put that card onto the battlefield, then shuffle.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RENEWAL, "Renewal", "{2}{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )))
        .spell(
            vec![],
            then_draw_next_upkeep(Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::Battlefield,
            )),
        )
}
