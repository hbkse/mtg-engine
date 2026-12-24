use crate::ids::ANKH_OF_MISHRA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Ankh of Mishra: Whenever a land enters, this artifact deals 2 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANKH_OF_MISHRA, "Ankh of Mishra", "{2}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(Land)),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text(
            "Whenever a land enters, this artifact deals 2 damage to that land's controller.",
        ),
    )
}
