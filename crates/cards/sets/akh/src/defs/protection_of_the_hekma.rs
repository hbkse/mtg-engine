use crate::ids::PROTECTION_OF_THE_HEKMA;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Protection of the Hekma: If a source an opponent controls would deal damage to you, prevent 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PROTECTION_OF_THE_HEKMA, "Protection of the Hekma", "{4}{W}")
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
            amount: PreventionAmount::N(Amount::Fixed(1)),
            then: None,
        }))
}
