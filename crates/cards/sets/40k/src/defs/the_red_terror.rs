use crate::helpers::*;
use crate::ids::THE_RED_TERROR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Red Terror: Advanced Species — Whenever a red source you control deals damage to one or more permanents and/or players, put a +1/+1 counter on The Red Terror.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_RED_TERROR,
        "The Red Terror",
        "{3}{R}",
        &["Tyranid"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rules 510.2 / 603.2c: once for all the damage a source deals at the
            // same time.
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any)
                    .color(Color::Red)
                    .you_control(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Advanced Species — Whenever a red source you control deals damage to one or more permanents and/or players, put a +1/+1 counter on The Red Terror."),
    )
}
