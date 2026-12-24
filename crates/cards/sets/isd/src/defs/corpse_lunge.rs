use crate::helpers::*;
use crate::ids::CORPSE_LUNGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Corpse Lunge: As an additional cost to cast this spell, exile a creature card from your graveyard.
// Corpse Lunge deals damage equal to the exiled card's power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CORPSE_LUNGE, "Corpse Lunge", "{2}{B}")
        .with_ability(Ability::AdditionalCost(Cost::ExileMatching(
            creature_card_in_your_graveyard(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::ExiledForCost,
                    what: Quantity::Power,
                },
            },
        )
}
