use crate::ids::THORNED_MOLOCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thorned Moloch: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// This creature has first strike as long as it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNED_MOLOCH,
        "Thorned Moloch",
        "{2}{R}",
        &["Lizard"],
        2,
        2,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
