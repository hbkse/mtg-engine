use crate::helpers::*;
use crate::ids::JOHTULL_WURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Johtull Wurm: Whenever this creature becomes blocked, it gets -2/-1 until end of turn for each creature blocking it beyond the first.
pub fn card() -> CardDefinition {
    let beyond_the_first = |per: i32| {
        Amount::Scaled(
            Box::new(Amount::Minus(
                Box::new(count(ObjectFilter::creature().in_combat_with_source())),
                Box::new(Amount::Fixed(1)),
            )),
            per,
        )
    };
    CardDefinition::creature(JOHTULL_WURM, "Johtull Wurm", "{5}{G}", &["Wurm"], 6, 6).with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: beyond_the_first(-2),
                toughness: beyond_the_first(-1),
            },
        )
        .with_text("Whenever this creature becomes blocked, it gets -2/-1 until end of turn for each creature blocking it beyond the first."),
    )
}
