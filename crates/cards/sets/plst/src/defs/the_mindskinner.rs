use crate::ids::THE_MINDSKINNER;
use mtg_engine_core::ability::{Ability, PreventionAmount, Restriction, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Mindskinner: The Mindskinner can't be blocked.
// If a source you control would deal damage to an opponent, prevent that damage and each opponent mills that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MINDSKINNER,
        "The Mindskinner",
        "{U}{U}{U}",
        &["Nightmare"],
        10,
        1,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    // Rule 615.5: "that many" is the damage prevented.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        to_player: Some(Who::Opponent),
        from: Some(ObjectFilter::in_zone(FilterZone::Any).you_control()),
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::Mill {
            player: PlayerRef::EachOpponent,
            count: Amount::EventAmount,
        })),
    }))
}
