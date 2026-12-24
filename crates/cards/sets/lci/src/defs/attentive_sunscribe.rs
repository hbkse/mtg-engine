use crate::ids::ATTENTIVE_SUNSCRIBE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Attentive Sunscribe: Whenever this creature becomes tapped, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATTENTIVE_SUNSCRIBE,
        "Attentive Sunscribe",
        "{1}{W}",
        &["Gnome"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever this creature becomes tapped, scry 1."),
    )
}
