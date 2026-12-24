use crate::helpers::*;
use crate::ids::PATH_OF_DISCOVERY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Path of Discovery: Whenever a creature you control enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PATH_OF_DISCOVERY, "Path of Discovery", "{3}{G}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            Effect::explores(Objects::Triggering),
        )
        .with_text("Whenever a creature you control enters, it explores."),
    )
}
