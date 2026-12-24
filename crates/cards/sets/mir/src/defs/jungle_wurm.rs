use crate::helpers::*;
use crate::ids::JUNGLE_WURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jungle Wurm: Whenever this creature becomes blocked, it gets -1/-1 until end of turn for each creature blocking it beyond the first.
pub fn card() -> CardDefinition {
    // One for each blocker beyond the first, none with no blocker left.
    let minus = || {
        Amount::Scaled(
            Box::new(Amount::at_least_zero(Amount::Plus(
                Box::new(count(ObjectFilter::creature().in_combat_with_source())),
                -1,
            ))),
            -1,
        )
    };
    CardDefinition::creature(JUNGLE_WURM, "Jungle Wurm", "{3}{G}{G}", &["Wurm"], 5, 5).with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: minus(),
                toughness: minus(),
            },
        )
        .with_text("Whenever this creature becomes blocked, it gets -1/-1 until end of turn for each creature blocking it beyond the first."),
    )
}
