use crate::helpers::*;
use crate::ids::NIGHT_NURSE_HEALER_OF_HEROES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Night Nurse, Healer of Heroes: Flash
// Lifelink
// When Night Nurse enters, choose target permanent card in your graveyard that was put there from anywhere this turn. Return it to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHT_NURSE_HEALER_OF_HEROES,
        "Night Nurse, Healer of Heroes",
        "{1}{W}",
        &["Human", "Doctor", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .entered_zone_this_turn(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Night Nurse enters, choose target permanent card in your graveyard that was put there from anywhere this turn. Return it to your hand."),
    )
}
