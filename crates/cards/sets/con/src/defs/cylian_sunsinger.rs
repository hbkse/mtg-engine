use crate::helpers::*;
use crate::ids::CYLIAN_SUNSINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cylian Sunsinger: {R}{G}{W}: This creature and each other creature with the same name as it get +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CYLIAN_SUNSINGER, "Cylian Sunsinger", "{1}{G}", &["Elf", "Shaman"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{R}{G}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(3, 3),
                // "Each other creature with the same name as it": compared
                // with this creature, never with itself.
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().with(Predicate::Not(Box::new(
                        Predicate::DifferentNameFrom(Box::new(ObjectFilter::attached_self())),
                    )))),
                    power: Amount::Fixed(3),
                    toughness: Amount::Fixed(3),
                },
            ]),
        )
        .with_text("{R}{G}{W}: This creature and each other creature with the same name as it get +3/+3 until end of turn."),
    )
}
