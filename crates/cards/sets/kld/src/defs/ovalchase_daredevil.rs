use crate::ids::OVALCHASE_DAREDEVIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ovalchase Daredevil: Whenever an artifact you control enters, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVALCHASE_DAREDEVIL,
        "Ovalchase Daredevil",
        "{3}{B}",
        &["Human", "Pilot"],
        4,
        2,
    )
    .with_ability(
        // Rule 113.6k: it works from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Whenever an artifact you control enters, you may return this card from your graveyard to your hand."),
    )
}
