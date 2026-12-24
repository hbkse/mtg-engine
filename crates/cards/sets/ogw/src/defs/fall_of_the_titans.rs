use crate::ids::FALL_OF_THE_TITANS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fall of the Titans: Surge {X}{R} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Fall of the Titans deals X damage to each of up to two targets.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALL_OF_THE_TITANS, "Fall of the Titans", "{X}{X}{R}")
        .with_ability(Ability::surge("{X}{R}"))
        // Rule 107.3a: X is announced for either cost.
        .spell(
            vec![TargetSpec::any_target().up_to(Amount::Fixed(2))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::X,
            },
        )
}
