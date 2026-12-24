use crate::ids::IRONHEART_CLEVER_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, CardType::Artifact};
use mtg_engine_core::target::ObjectFilter;

// Ironheart, Clever Champion: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Flying
// Noncreature spells you cast have improvise.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONHEART_CLEVER_CHAMPION,
        "Ironheart, Clever Champion",
        "{4}{U}",
        &["Human", "Hero"],
        3,
        4,
    )
    .also_type(Artifact)
    .legendary()
    .with_ability(Ability::improvise())
    .with_keywords(&[Flying])
    // Rule 610.5: each such spell gains improvise as it's cast.
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().not_type(CardType::Creature),
        ability: Box::new(Ability::improvise()),
    }))
}
