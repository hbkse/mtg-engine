use crate::helpers::*;
use crate::ids::CHANDRA_THE_FIREBRAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Chandra, the Firebrand: +1: Chandra deals 1 damage to any target.
// −2: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
// −6: Chandra deals 6 damage to each of up to six targets.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_THE_FIREBRAND,
        "Chandra, the Firebrand",
        "{3}{R}",
        "Chandra",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(1, vec![TargetSpec::any_target()], Effect::damage(1, 0))
            .with_text("+1: Chandra deals 1 damage to any target."),
    )
    .with_ability(
        // Rule 603.7b: a delayed trigger that ends with the turn.
        Ability::loyalty(
            -2,
            vec![],
            Effect::Delayed {
                at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                targets: vec![],
                this_turn: true,
            },
        )
        .with_text("−2: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![TargetSpec::any_target().up_to(Amount::Fixed(6))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(6),
            },
        )
        .with_text("−6: Chandra deals 6 damage to each of up to six targets."),
    )
}
