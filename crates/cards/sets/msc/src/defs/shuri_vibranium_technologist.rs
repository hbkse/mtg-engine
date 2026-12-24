use crate::ids::SHURI_VIBRANIUM_TECHNOLOGIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Shuri, Vibranium Technologist: Vigilance
// When Shuri enters, choose one —
// • Create a 1/1 colorless Robot Hero artifact creature token with flying.
// • Draw a card.
pub fn card() -> CardDefinition {
    // Scryfall has no card for this token (the Robot Hero token is 2/1).
    let robot_hero = CardDefinition::creature_token("Robot Hero", &[], &["Robot", "Hero"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(
        SHURI_VIBRANIUM_TECHNOLOGIST,
        "Shuri, Vibranium Technologist",
        "{2}{W/U}",
        &["Human", "Artificer", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::create_tokens(robot_hero, 1)),
                (vec![], Effect::draw(1)),
            ],
            false,
        )
        .with_text("When Shuri enters, choose one —"),
    )
}
