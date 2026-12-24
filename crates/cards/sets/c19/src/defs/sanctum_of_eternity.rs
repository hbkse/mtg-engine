use crate::helpers::mana;
use crate::ids::SANCTUM_OF_ETERNITY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Sanctum of Eternity: {T}: Add {C}.
// {2}, {T}: Return target commander you own from the battlefield to your hand. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(SANCTUM_OF_ETERNITY, "Sanctum of Eternity")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            // Rule 903.3: outside a Commander game there is no target.
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::YourTurn),
                ..ActivatedAbility::new(
                    vec![mana("{2}"), Cost::Tap],
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .commander()
                            .owned_by(ControllerFilter::You),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                )
            })
            .with_text("{2}, {T}: Return target commander you own from the battlefield to your hand. Activate only during your turn."),
        )
}
