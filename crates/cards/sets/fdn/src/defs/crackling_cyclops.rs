use crate::ids::CRACKLING_CYCLOPS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crackling Cyclops: Whenever you cast a noncreature spell, this creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRACKLING_CYCLOPS,
        "Crackling Cyclops",
        "{2}{R}",
        &["Cyclops", "Wizard"],
        0,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().not_type(Creature)),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text(
            "Whenever you cast a noncreature spell, this creature gets +3/+0 until end of turn.",
        ),
    )
}
