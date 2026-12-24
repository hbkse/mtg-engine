use crate::helpers::*;
use crate::ids::RAVENING_WARG;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ravening Warg: Deathtouch
// Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVENING_WARG, "Ravening Warg", "{1}{B}", &["Wolf"], 2, 2)
        .with_keywords(&[Deathtouch])
        // Rule 603.2: "while" is checked only as it attacks.
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: ferocious(),
                },
                vec![],
                Effect::gain_life(2),
            )
            .with_text("Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater, you gain 2 life."),
        )
}
