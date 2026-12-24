use crate::helpers::*;
use crate::ids::ARC_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arc Mage: {2}{R}, {T}, Discard a card: This creature deals 2 damage divided as you choose among one or two targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARC_MAGE, "Arc Mage", "{2}{R}", &["Human", "Spellshaper"], 2, 2)
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap, Cost::DiscardCard],
            // Rule 601.2d: the division is announced with the targets.
            vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("{2}{R}, {T}, Discard a card: This creature deals 2 damage divided as you choose among one or two targets."),
    )
}
