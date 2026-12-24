use crate::ids::MONGREL_PACK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;

// Mongrel Pack: When this creature dies during combat, create four 1/1 green Dog creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MONGREL_PACK, "Mongrel Pack", "{3}{G}", &["Dog"], 4, 1)
        // Rule 603.2: "during combat" is part of the trigger event.
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::this_dies()),
                    condition: Condition::DuringCombat {
                        before_blockers: false,
                    },
                },
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token("Dog", &[Color::Green], &["Dog"], 1, 1),
                    4,
                ),
            )
            .with_text(
                "When this creature dies during combat, create four 1/1 green Dog creature tokens.",
            ),
        )
}
