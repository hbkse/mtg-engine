use crate::helpers::*;
use crate::ids::ROPE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rope: Equipped creature gets +1/+2, has reach, and can't be blocked by more than one creature.
// {2}, Sacrifice this Equipment: Draw a card.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ROPE, "Rope", "{G}", "{3}")
        .with_subtypes(&["Clue", "Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::MaxBlockers(1),
        }))
        .with_ability(clue_draw("Equipment"))
}
