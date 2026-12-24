use crate::helpers::*;
use crate::ids::SUN_WARRIORS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Sun Warriors: Firebending X, where X is the number of creatures you control. (Whenever this creature attacks, add X {R}. This mana lasts until end of combat.)
// {5}: Create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_WARRIORS,
        "Sun Warriors",
        "{2}{R}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        5,
    )
    .with_ability(Ability::firebending_x(count(creatures_you_control())))
    .with_ability(
        Ability::activated(vec![mana("{5}")], vec![], create_ally(1))
            .with_text("{5}: Create a 1/1 white Ally creature token."),
    )
}
