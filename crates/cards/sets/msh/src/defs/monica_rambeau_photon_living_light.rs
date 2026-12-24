use crate::helpers::*;
use crate::ids::MONICA_RAMBEAU_PHOTON_LIVING_LIGHT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Monica Rambeau: Flying, prowess
// {2}{R}{W}{W}: Transform Monica Rambeau. Activate only as a sorcery.
// // Photon, Living Light: Flying, hexproof, prowess
// Whenever you cast a noncreature spell, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONICA_RAMBEAU_PHOTON_LIVING_LIGHT,
        "Monica Rambeau",
        "{2}{W}",
        &["Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::prowess())
    .with_ability(transform_ability(
        "{2}{R}{W}{W}",
        "{2}{R}{W}{W}: Transform Monica Rambeau. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            MONICA_RAMBEAU_PHOTON_LIVING_LIGHT,
            "Photon, Living Light",
            "{2}{R}{W}{W}",
            &["Elemental", "Hero"],
            4,
            4,
        )
        .legendary()
        .with_keywords(&[Flying, Hexproof])
        .with_ability(Ability::prowess())
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().not_type(Creature)),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::creature().you_control().other()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on each other creature you control."),
        ),
    )
}
