use crate::ids::DINGUS_EGG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dingus Egg: Whenever a land is put into a graveyard from the battlefield, this artifact deals 2 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DINGUS_EGG, "Dingus Egg", "{4}").with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(Land),
                FilterZone::Battlefield,
            ),
            vec![],
            // Its controller as it last existed on the battlefield.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever a land is put into a graveyard from the battlefield, this artifact deals 2 damage to that land's controller."),
    )
}
