use crate::ids::TATTERKITE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Tatterkite: Flying. This creature can't have counters put on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TATTERKITE, "Tatterkite", "{3}", &["Scarecrow"], 2, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::cant_have_counters(
            ObjectFilter::attached_self(),
            None,
        )))
}
