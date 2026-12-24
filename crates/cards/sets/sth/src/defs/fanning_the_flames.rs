use crate::ids::FANNING_THE_FLAMES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fanning the Flames: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Fanning the Flames deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FANNING_THE_FLAMES, "Fanning the Flames", "{X}{R}{R}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
}
