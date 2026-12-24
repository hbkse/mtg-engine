use crate::ids::TRAXOS_ACADEMY_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Traxos, Academy Guardian: This spell costs {2} less to cast if you've cast a noncreature spell this turn. Flying, vigilance Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAXOS_ACADEMY_GUARDIAN,
        "Traxos, Academy Guardian",
        "{3}{U}",
        &["Dragon", "Construct"],
        1,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: None,
        condition: Some(Condition::AmountAtLeast {
            amount: Amount::spells_cast_this_turn(
                ObjectFilter::spell()
                    .not_type(CardType::Creature)
                    .you_control(),
            ),
            n: 1,
        }),
    })
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::prowess())
}
