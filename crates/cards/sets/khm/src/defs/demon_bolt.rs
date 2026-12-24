use crate::helpers::*;
use crate::ids::DEMON_BOLT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Demon Bolt: Demon Bolt deals 4 damage to target creature or planeswalker.
// Foretell {R}
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEMON_BOLT, "Demon Bolt", "{2}{R}")
        .with_ability(Ability::foretell("{R}"))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            },
        )
}
