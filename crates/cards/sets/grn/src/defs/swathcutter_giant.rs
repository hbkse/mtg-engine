use crate::ids::SWATHCUTTER_GIANT;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Swathcutter Giant: Vigilance
// Whenever this creature attacks, it deals 1 damage to each creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWATHCUTTER_GIANT,
        "Swathcutter Giant",
        "{4}{R}{W}",
        &["Giant", "Soldier"],
        5,
        5,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_attacks(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            ),
            amount: Amount::Fixed(1),
        })
        .with_text("Whenever this creature attacks, it deals 1 damage to each creature defending player controls."),
    )
}
