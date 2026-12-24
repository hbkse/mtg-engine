use crate::ids::VRYN_WINGMARE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Vryn Wingmare: Flying
// Noncreature spells cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VRYN_WINGMARE, "Vryn Wingmare", "{2}{W}", &["Pegasus"], 2, 1)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().not_type(CardType::Creature),
            amount: 1,
        }))
}
