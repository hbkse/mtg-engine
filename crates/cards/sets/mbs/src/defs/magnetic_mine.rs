use crate::ids::MAGNETIC_MINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Magnetic Mine: Whenever another artifact is put into a graveyard from the battlefield, this artifact deals 2 damage to that artifact's controller.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MAGNETIC_MINE, "Magnetic Mine", "{4}").with_ability(
        // Its controller as it left the battlefield (rule 603.10a).
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .other(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever another artifact is put into a graveyard from the battlefield, this artifact deals 2 damage to that artifact's controller."),
    )
}
