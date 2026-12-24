use crate::ids::HEARTSTONE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Heartstone: Activated abilities of creatures cost {1} less to activate. This effect can't reduce the mana in that cost to less than one mana.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEARTSTONE, "Heartstone", "{3}")
        // Rules 602.2b / 601.2f / 118.7a: never below one mana.
        .with_ability(Ability::Static(
            StaticAbility::activation_cost_reduction(ObjectFilter::creature(), Amount::Fixed(1))
                .leaving_at_least(1),
        ))
}
