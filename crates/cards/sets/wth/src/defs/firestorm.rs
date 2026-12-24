use crate::ids::FIRESTORM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Firestorm: As an additional cost to cast this spell, discard X cards.
// Firestorm deals X damage to each of X targets.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRESTORM, "Firestorm", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![TargetSpec::any_target().exactly(Amount::X)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::X,
            },
        )
}
