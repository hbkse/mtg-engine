use crate::ids::MONGOOSE_LIZARD;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mongoose Lizard: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, it deals 1 damage to any target.
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONGOOSE_LIZARD,
        "Mongoose Lizard",
        "{4}{R}{R}",
        &["Mongoose", "Lizard"],
        5,
        6,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature enters, it deals 1 damage to any target."),
    )
    .with_ability(Ability::typecycling("Mountain", "{2}"))
}
