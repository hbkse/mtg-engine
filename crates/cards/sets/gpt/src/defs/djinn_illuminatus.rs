use crate::ids::DJINN_ILLUMINATUS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Djinn Illuminatus: ({U/R} can be paid with either {U} or {R}.)
// Flying
// Each instant and sorcery spell you cast has replicate. The replicate cost is equal to its mana cost. (When you cast it, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DJINN_ILLUMINATUS,
        "Djinn Illuminatus",
        "{5}{U/R}{U/R}",
        &["Djinn"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
        ability: Box::new(Ability::replicate_its_mana_cost()),
    }))
}
