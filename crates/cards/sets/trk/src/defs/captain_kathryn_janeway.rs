use crate::helpers::*;
use crate::ids::CAPTAIN_KATHRYN_JANEWAY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Captain Kathryn Janeway: You may play an additional land on each of your turns.
// Whenever Captain Janeway or another creature you control enters, that creature explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_KATHRYN_JANEWAY,
        "Captain Kathryn Janeway",
        "{3}{G}",
        &["Human", "Officer"],
        2,
        3,
    )
    .legendary()
    // Rule 305.2.
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![],
            Effect::explores(Objects::Triggering),
        )
        .with_text("Whenever Captain Janeway or another creature you control enters, that creature explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card back or put it into your graveyard.)"),
    )
}
