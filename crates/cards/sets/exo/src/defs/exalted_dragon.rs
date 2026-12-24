use crate::ids::EXALTED_DRAGON;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Exalted Dragon: Flying
// This creature can't attack unless you sacrifice a land. (This cost is paid as attackers are declared.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXALTED_DRAGON,
        "Exalted Dragon",
        "{4}{W}{W}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 508.1h: a cost to attack that isn't mana.
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(ObjectFilter::attached_self(), Who::Any, ManaCost::default())
            .or_planeswalkers()
            .with_other_costs(vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(CardType::Land),
            )]),
    ))
}
