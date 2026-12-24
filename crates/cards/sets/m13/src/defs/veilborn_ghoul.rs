use crate::ids::VEILBORN_GHOUL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Veilborn Ghoul: This creature can't block.
// Whenever a Swamp you control enters, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEILBORN_GHOUL,
        "Veilborn Ghoul",
        "{4}{B}",
        &["Zombie"],
        4,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        // Rule 113.6k: the ability works only from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::enters(ObjectFilter::permanent().subtype("Swamp").you_control()),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Whenever a Swamp you control enters, you may return this card from your graveyard to your hand."),
    )
}
