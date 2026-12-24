use crate::helpers::*;
use crate::ids::ANALYZE_THE_POLLEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Analyze the Pollen: As an additional cost to cast this spell, you may collect evidence 8. (Exile cards with total mana value 8 or greater from your graveyard.)
// Search your library for a basic land card. If evidence was collected, instead search your library for a creature or land card. Reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANALYZE_THE_POLLEN, "Analyze the Pollen", "{G}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(8)))
        .spell(
            vec![],
            Effect::if_else(
                Condition::AdditionalCostPaid,
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .with_type(CardType::Land),
                    1,
                    CardDestination::Hand,
                ),
                search_basic_lands(1, CardDestination::Hand),
            ),
        )
}
