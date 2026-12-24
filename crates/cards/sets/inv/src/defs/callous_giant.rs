use crate::ids::CALLOUS_GIANT;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Callous Giant: If a source would deal 3 or less damage to this creature, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALLOUS_GIANT,
        "Callous Giant",
        "{4}{R}{R}",
        &["Giant"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::AllIfAtMost(Amount::Fixed(3)),
        then: None,
    }))
}
