use crate::ids::TAKE_POSSESSION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Take Possession: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Enchant permanent
// You control enchanted permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TAKE_POSSESSION,
        "Take Possession",
        "{5}{U}{U}",
        ObjectFilter::permanent(),
    )
    .with_keywords(&[Keyword::SplitSecond])
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
