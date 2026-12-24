use crate::helpers::*;
use crate::ids::MINERS_GUIDEWING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Miner's Guidewing: Flying, vigilance
// When this creature dies, target creature you control explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINERS_GUIDEWING,
        "Miner's Guidewing",
        "{W}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::explores(Objects::Target(0)),
        )
        .with_text("When this creature dies, target creature you control explores."),
    )
}
