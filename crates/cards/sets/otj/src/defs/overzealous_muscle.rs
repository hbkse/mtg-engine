use crate::ids::OVERZEALOUS_MUSCLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Overzealous Muscle: Whenever you commit a crime during your turn, this creature gains indestructible until end of turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime. Damage and effects that say "destroy" don't destroy a creature with indestructible.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERZEALOUS_MUSCLE,
        "Overzealous Muscle",
        "{4}{B}",
        &["Ogre", "Mercenary"],
        5,
        4,
    )
    .with_ability(
        // Rules 700.13 / 603.2: "during your turn" is part of the trigger
        // event, not an intervening "if".
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::commits_crime(Who::You)),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("Whenever you commit a crime during your turn, this creature gains indestructible until end of turn."),
    )
}
