use crate::ids::RAMPAGING_FEROCIDON;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Rampaging Ferocidon: Menace
// Players can't gain life.
// Whenever another creature enters, this creature deals 1 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_FEROCIDON,
        "Rampaging Ferocidon",
        "{2}{R}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever another creature enters, this creature deals 1 damage to that creature's controller."),
    )
}
