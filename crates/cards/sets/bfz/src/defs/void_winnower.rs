use crate::ids::VOID_WINNOWER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Void Winnower: Your opponents can't cast spells with even mana values. (Zero is even.) Your opponents can't block with creatures with even mana values.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOID_WINNOWER, "Void Winnower", "{9}", &["Eldrazi"], 11, 9)
        // Rule 601.3a: judged with X chosen.
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().even_mana_value(),
            casters: Who::Opponent,
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature()
                .opponent_controls()
                .even_mana_value(),
            restriction: Restriction::CantBlock,
        }))
}
