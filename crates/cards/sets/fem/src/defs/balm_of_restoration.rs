use crate::helpers::*;
use crate::ids::BALM_OF_RESTORATION;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Balm of Restoration: {1}, {T}, Sacrifice this artifact: Choose one —
// • You gain 2 life.
// • Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BALM_OF_RESTORATION, "Balm of Restoration", "{2}").with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(vec![], Effect::gain_life(2)),
                SpellMode::new(
                    vec![TargetSpec::any_target()],
                    Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
                ),
            ],
            ..ActivatedAbility::new(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{1}, {T}, Sacrifice this artifact: Choose one —"),
    )
}
