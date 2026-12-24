use crate::ids::WHIRLWIND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Whirlwind: Destroy all creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHIRLWIND, "Whirlwind", "{2}{G}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )),
    )
}
