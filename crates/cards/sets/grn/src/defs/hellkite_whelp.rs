use crate::ids::HELLKITE_WHELP;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Hellkite Whelp: Flying
// Whenever this creature attacks, it deals 1 damage to target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HELLKITE_WHELP, "Hellkite Whelp", "{4}{R}", &["Dragon"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever this creature attacks, it deals 1 damage to target creature defending player controls."),
        )
}
