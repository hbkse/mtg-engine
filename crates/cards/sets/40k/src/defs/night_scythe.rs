use crate::helpers::*;
use crate::ids::NIGHT_SCYTHE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Night Scythe: Flying
// Invasion Beams — When this Vehicle enters, create a 2/2 black Necron Warrior artifact creature token.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NIGHT_SCYTHE, "Night Scythe", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("40k", token_ids::NECRON_WARRIOR), 1),
            )
            .with_text("Invasion Beams — When this Vehicle enters, create a 2/2 black Necron Warrior artifact creature token."),
        )
        .with_ability(Ability::crew(2))
}
