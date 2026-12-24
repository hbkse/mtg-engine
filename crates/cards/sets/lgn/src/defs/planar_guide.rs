use crate::helpers::*;
use crate::ids::PLANAR_GUIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Planar Guide: {3}{W}, Exile this creature: Exile all creatures. At the beginning of the next end step, return those cards to the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLANAR_GUIDE,
        "Planar Guide",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}"), Cost::ExileThis],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::creature())).named("exiled"),
                at_next_end_step(return_under_owners_control(Objects::named("exiled"))),
            ]),
        )
        .with_text("{3}{W}, Exile this creature: Exile all creatures. At the beginning of the next end step, return those cards to the battlefield under their owners' control."),
    )
}
