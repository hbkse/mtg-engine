use crate::ids::INSPIRING_STATUARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Inspiring Statuary: Nonartifact spells you cast have improvise. (Your artifacts can help cast those spells. Each artifact you tap after you're done activating mana abilities pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INSPIRING_STATUARY, "Inspiring Statuary", "{3}").with_ability(
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().not_type(CardType::Artifact),
            ability: Box::new(Ability::improvise()),
        }),
    )
}
