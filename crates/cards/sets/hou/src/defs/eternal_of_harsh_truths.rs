use crate::ids::ETERNAL_OF_HARSH_TRUTHS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
// Whenever this creature attacks and isn't blocked, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETERNAL_OF_HARSH_TRUTHS,
        "Eternal of Harsh Truths",
        "{2}{U}",
        &["Zombie", "Cleric"],
        1,
        3,
    )
    .with_ability(Ability::afflict(2))
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature attacks and isn't blocked, draw a card."),
    )
}
