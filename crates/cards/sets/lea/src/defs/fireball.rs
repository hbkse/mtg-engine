use crate::ids::FIREBALL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fireball: This spell costs {1} more to cast for each target beyond the
// first. Fireball deals X damage divided evenly, rounded down, among any
// number of targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIREBALL, "Fireball", "{X}{R}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreBy(Amount::Plus(
            Box::new(Amount::TargetsChosen),
            -1,
        )))
        .spell(
            vec![TargetSpec::any_target().any_number()],
            // Rule 107.1a: each target is dealt X / (targets), rounded down.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Quotient {
                    of: Box::new(Amount::X),
                    by: Box::new(Amount::TargetsChosen),
                    round_up: false,
                },
            },
        )
}
