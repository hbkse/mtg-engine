use crate::helpers::*;
use crate::ids::FIGHTER_CLASS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fighter Class: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, search your library for an Equipment card, reveal it, put it into your hand, then shuffle.
// {1}{R}{W}: Level 2
// Equip abilities you activate cost {2} less to activate.
// {3}{R}{W}: Level 3
// Whenever a creature you control attacks, up to one target creature blocks it this combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::class(FIGHTER_CLASS, "Fighter Class", "{R}{W}")
        .with_ability(
            Ability::when_enters(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Equipment"),
                1,
                CardDestination::Hand,
            ))
            .with_text("When this Class enters, search your library for an Equipment card, reveal it, put it into your hand, then shuffle."),
        )
        .class_level(
            2,
            "{1}{R}{W}",
            vec![Ability::Static(StaticAbility::EquipCostReduction {
                targeting: None,
                equipment: None,
                amount: 2,
            })],
        )
        .class_level(
            3,
            "{3}{R}{W}",
            vec![
                // Rule 509.1c: that creature must block that attacker (the
                // event's object, after the chosen target).
                Ability::triggered(
                    Trigger::attacks(creatures_you_control()),
                    vec![TargetSpec::object(ObjectFilter::creature()).up_to(Amount::Fixed(1))],
                    Effect::must_block(Objects::Target(0), Objects::Triggering),
                )
                .with_text("Whenever a creature you control attacks, up to one target creature blocks it this combat if able."),
            ],
        )
}
