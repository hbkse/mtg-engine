use crate::helpers::*;
use crate::ids::HARROW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harrow: As an additional cost to cast this spell, sacrifice a land.
// Search your library for up to two basic land cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARROW, "Harrow", "{2}{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )))
        .spell(vec![], search_basic_lands(2, CardDestination::Battlefield))
}
