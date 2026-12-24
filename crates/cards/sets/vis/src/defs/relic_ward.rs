use crate::helpers::*;
use crate::ids::RELIC_WARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Relic Ward: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step.
// Enchant artifact
// Enchanted artifact has shroud. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    flash_until_cleanup(CardDefinition::aura(
        RELIC_WARD,
        "Relic Ward",
        "{1}{W}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    ))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
}
