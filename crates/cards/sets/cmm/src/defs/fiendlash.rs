use crate::helpers::*;
use crate::ids::FIENDLASH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fiendlash: Equipped creature gets +2/+0 and has reach.
// Whenever equipped creature is dealt damage, it deals damage equal to its power to target player or planeswalker.
// Equip {2}{R}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FIENDLASH, "Fiendlash", "{1}{R}", "{2}{R}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached()),
                vec![TargetSpec::player_or_planeswalker()],
                // Rule 608.2h: its power as it resolves, or as it last existed.
                deals_its(Objects::Triggering, DamageTo::Target(0), Quantity::Power),
            )
            .with_text("Whenever equipped creature is dealt damage, it deals damage equal to its power to target player or planeswalker."),
        )
}
