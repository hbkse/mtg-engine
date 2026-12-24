use crate::helpers::*;
use crate::ids::NIGHTHOWL_PURSUER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nighthowl Pursuer: Menace (This creature can't be blocked except by two or more creatures.)
// Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTHOWL_PURSUER,
        "Nighthowl Pursuer",
        "{B}",
        &["Wolf"],
        1,
        1,
    )
    .with_keywords(&[Menace])
    // Rule 603.2: "while" is checked only as it attacks.
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: ferocious(),
            },
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater, this creature gets +2/+2 until end of turn."),
    )
}
