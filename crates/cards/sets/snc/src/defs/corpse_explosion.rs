use crate::helpers::*;
use crate::ids::CORPSE_EXPLOSION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Corpse Explosion: As an additional cost to cast this spell, exile a creature card from your graveyard.
// Corpse Explosion deals damage equal to the exiled card's power to each creature and each planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CORPSE_EXPLOSION, "Corpse Explosion", "{1}{B}{R}")
        .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
            creature_card_in_your_graveyard(),
        )))
        .spell(
            vec![],
            // Rules 118.8 / 608.2h: "the exiled card" is the one exiled to
            // pay the cost, as it is in exile (a copy has it too, 707.10).
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                ),
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                },
            },
        )
}
