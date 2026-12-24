use crate::helpers::*;
use crate::ids::SITA_VARMA_MASKED_RACER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Sita Varma, Masked Racer: Exhaust — {X}{G}{G}{U}: Put X +1/+1 counters on Sita Varma. Then you may have the base power and toughness of each other creature you control become equal to Sita Varma's power until end of turn. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    let sitas_power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        SITA_VARMA_MASKED_RACER,
        "Sita Varma, Masked Racer",
        "{G}{U}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{X}{G}{G}{U}"))],
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::X,
                },
                Effect::Optional {
                    effect: Box::new(Effect::set_base_power_toughness(
                        Objects::Matching(creatures_you_control().other()),
                        sitas_power(),
                        sitas_power(),
                        true,
                    )),
                },
            ]),
            false,
        )
        .with_text("Exhaust — {X}{G}{G}{U}: Put X +1/+1 counters on Sita Varma. Then you may have the base power and toughness of each other creature you control become equal to Sita Varma's power until end of turn."),
    )
}
