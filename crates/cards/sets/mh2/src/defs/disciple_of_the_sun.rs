use crate::helpers::*;
use crate::ids::DISCIPLE_OF_THE_SUN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Disciple of the Sun: Lifelink
// When this creature enters, return target permanent card with mana value 3 or less from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLE_OF_THE_SUN,
        "Disciple of the Sun",
        "{4}{W}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(permanent_card(FilterZone::Graveyard).you_control().max_mana_value(3))],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target permanent card with mana value 3 or less from your graveyard to your hand."),
    )
}
