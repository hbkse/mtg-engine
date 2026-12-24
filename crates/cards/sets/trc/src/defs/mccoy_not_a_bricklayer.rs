use crate::helpers::*;
use crate::ids::MCCOY_NOT_A_BRICKLAYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// McCoy, Not a Bricklayer: Whenever McCoy or another Doctor you control enters, put a +1/+1 counter on each creature you control.
// Creatures you control with counters on them have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MCCOY_NOT_A_BRICKLAYER,
        "McCoy, Not a Bricklayer",
        "{3}{G}{W}",
        &["Human", "Doctor"],
        0,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Doctor").you_control(),
            ])),
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control())),
        )
        .with_text("Whenever McCoy or another Doctor you control enters, put a +1/+1 counter on each creature you control."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().with_any_counter(),
        Keyword::Lifelink,
    ))
}
