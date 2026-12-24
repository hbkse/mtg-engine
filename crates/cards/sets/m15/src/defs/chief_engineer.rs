use crate::ids::CHIEF_ENGINEER;
use mtg_engine_core::ability::{Ability, Keyword::Convoke, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Chief Engineer: Artifact spells you cast have convoke. (Your creatures can help cast those spells. Each creature you tap while casting an artifact spell pays for {1} or one mana of that creature's color.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIEF_ENGINEER,
        "Chief Engineer",
        "{1}{U}",
        &["Vedalken", "Artificer"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().with_type(CardType::Artifact),
        ability: Box::new(Ability::Keyword(Convoke)),
    }))
}
