use crate::helpers::*;
use crate::ids::WAY_OF_THE_HEALER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Way of the Healer: When Way of the Healer enters, empower Jace 5. (...)
// Planeswalkers you control have "[−2]: Create a 2/2 colorless Wizard Soldier creature token named Cadet. Surveil 1."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAY_OF_THE_HEALER, "Way of the Healer", "{3}{W}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::empower_jace(5))
                .with_text("When Way of the Healer enters, empower Jace 5."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: planeswalkers_you_control(),
            ability: Box::new(
                Ability::loyalty(
                    -2,
                    vec![],
                    Effect::seq(vec![
                        Effect::create_tokens(token("fra", token_ids::CADET), 1),
                        Effect::surveil(1),
                    ]),
                )
                .with_text("−2: Create a 2/2 colorless Wizard Soldier creature token named Cadet. Surveil 1."),
            ),
        }))
}
