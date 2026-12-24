use crate::helpers::*;
use crate::ids::WAY_OF_THE_WILDSPEAKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Way of the Wildspeaker: When Way of the Wildspeaker enters, empower Jace 7. (Put seven loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// Planeswalkers you control have "[−4]: Create a 4/4 green Beast creature token with trample."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAY_OF_THE_WILDSPEAKER, "Way of the Wildspeaker", "{4}{G}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::empower_jace(7))
                .with_text("When Way of the Wildspeaker enters, empower Jace 7."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: planeswalker().you_control(),
            ability: Box::new(
                Ability::loyalty(
                    -4,
                    vec![],
                    Effect::create_tokens(token("fra", token_ids::BEAST_4_4_GREEN_TRAMPLE), 1),
                )
                .with_text("−4: Create a 4/4 green Beast creature token with trample."),
            ),
        }))
}
