use crate::ids::SUPREME_VERDICT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Supreme Verdict: This spell can't be countered.
// Destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUPREME_VERDICT, "Supreme Verdict", "{1}{W}{W}{U}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
}
