use crate::helpers::*;
use crate::ids::DRAUGR_RECRUITER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Draugr Recruiter: Boast — {3}{B}: Return target creature card from your graveyard to your hand. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAUGR_RECRUITER,
        "Draugr Recruiter",
        "{3}{B}",
        &["Zombie", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{3}{B}")],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Boast — {3}{B}: Return target creature card from your graveyard to your hand."),
    )
}
