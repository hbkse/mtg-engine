use crate::ids::EVERLASTING_TORMENT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Everlasting Torment: Players can't gain life.
// Damage can't be prevented.
// All damage is dealt as though its source had wither. (A source with wither deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EVERLASTING_TORMENT, "Everlasting Torment", "{2}{B/R}")
        .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
        // Rule 615.12.
        .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented()))
        // Rules 120.3d / 702.80a.
        .with_ability(Ability::Static(
            StaticAbility::DamageDealtAsThoughSourceHad {
                keyword: Keyword::Wither,
                from: None,
                to: None,
            },
        ))
}
