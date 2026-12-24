use crate::helpers::*;
use crate::ids::MASTER_OF_BARBS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Master of Barbs: Menace. Whenever one or more opponents are dealt noncombat damage, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_BARBS,
        "Master of Barbs",
        "{1}{R}",
        &["Lizard", "Bard"],
        2,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(ObjectFilter::in_zone(FilterZone::Any), Some(false), DamageRecipient::Player(Who::Opponent)),
            vec![],
            pump_all(creatures_you_control(), Amount::Fixed(1)),
        )
        .with_text("Whenever one or more opponents are dealt noncombat damage, creatures you control get +1/+0 until end of turn."),
    )
}
