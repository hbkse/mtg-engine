use crate::ids::SILVERQUILL_LECTURER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Silverquill Lecturer: Creature spells you cast have demonstrate. (Whenever you cast a creature spell, you may copy it. If you do, choose an opponent to also copy it. Each copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERQUILL_LECTURER,
        "Silverquill Lecturer",
        "{4}{W}",
        &["Kor", "Wizard"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        ability: Box::new(Ability::demonstrate()),
    }))
}
