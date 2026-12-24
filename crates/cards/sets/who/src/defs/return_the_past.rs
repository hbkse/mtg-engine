use crate::helpers::instant_or_sorcery_in_your_graveyard;
use crate::ids::RETURN_THE_PAST;
use mtg_engine_core::ability::{Ability, KeywordCost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Return the Past: During your turn, each instant and sorcery card in your graveyard has flashback. Its flashback cost is equal to its mana cost.
pub fn card() -> CardDefinition {
    // Rule 702.34a.
    CardDefinition::enchantment(RETURN_THE_PAST, "Return the Past", "{4}{R}{R}").with_ability(
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: instant_or_sorcery_in_your_graveyard(),
                ability: Box::new(Ability::Flashback(KeywordCost::ItsManaCost)),
            },
        ),
    )
}
