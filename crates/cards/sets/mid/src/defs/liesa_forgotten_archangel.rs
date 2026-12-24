use crate::helpers::*;
use crate::ids::LIESA_FORGOTTEN_ARCHANGEL;
use mtg_engine_core::ability::{
    Ability, Instead,
    Keyword::{Flying, Lifelink},
    ProposedEvent, StaticAbility, Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Liesa, Forgotten Archangel: Flying, lifelink
// Whenever another nontoken creature you control dies, return that card to its owner's hand at the beginning of the next end step.
// If a creature an opponent controls would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIESA_FORGOTTEN_ARCHANGEL,
        "Liesa, Forgotten Archangel",
        "{2}{W}{W}{B}",
        &["Angel"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().token(false).other()),
            vec![],
            at_next_end_step(Effect::ReturnToHand(Objects::Triggering)),
        )
        .with_text("Whenever another nontoken creature you control dies, return that card to its owner's hand at the beginning of the next end step."),
    )
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().opponent_controls(),
        },
        instead: Instead::Exile,
    }))
}
