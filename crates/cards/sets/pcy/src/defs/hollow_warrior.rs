use crate::ids::HOLLOW_WARRIOR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Hollow Warrior: This creature can't attack or block unless you tap an untapped creature you control not declared as an attacking or blocking creature this combat. (This cost is paid as attackers or blockers are declared.)
pub fn card() -> CardDefinition {
    // Rules 508.1h / 509.1d: a cost, paid as it's declared.
    let tap = || {
        vec![Cost::tap_matching(
            ObjectFilter::creature()
                .you_control()
                .declared_this_combat(false),
            1,
        )]
    };
    CardDefinition::creature(
        HOLLOW_WARRIOR,
        "Hollow Warrior",
        "{4}",
        &["Golem", "Warrior"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(ObjectFilter::attached_self(), Who::Any, ManaCost::default())
            .or_planeswalkers()
            .with_other_costs(tap()),
    ))
    .with_ability(Ability::Static(
        StaticAbility::cost_to_block(ObjectFilter::attached_self(), ManaCost::default())
            .with_other_costs(tap()),
    ))
}
