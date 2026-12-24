use crate::helpers::*;
use crate::ids::TRIUMPHANT_ADVENTURER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Triumphant Adventurer: Deathtouch
// During your turn, this creature has first strike.
// Whenever this creature attacks, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRIUMPHANT_ADVENTURER,
        "Triumphant Adventurer",
        "{W}{B}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::when_attacks(Effect::venture())
            .with_text("Whenever this creature attacks, venture into the dungeon."),
    )
}
