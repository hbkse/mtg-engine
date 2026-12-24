use crate::ids::PLAGUE_WIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Plague Wight: Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAGUE_WIGHT, "Plague Wight", "{1}{B}", &["Zombie"], 2, 1).with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            // Rule 608.2h: "it" as it last existed if it has left.
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().in_combat_with_source()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        )
        .with_text("Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn."),
    )
}
