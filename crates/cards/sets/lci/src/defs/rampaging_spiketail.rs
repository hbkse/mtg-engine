use crate::helpers::*;
use crate::ids::RAMPAGING_SPIKETAIL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rampaging Spiketail: When this creature enters, target creature you control gets +2/+0 and gains indestructible until end of turn.
// Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_SPIKETAIL,
        "Rampaging Spiketail",
        "{4}{B}{B}",
        &["Dinosaur"],
        5,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        )
        .with_text("When this creature enters, target creature you control gets +2/+0 and gains indestructible until end of turn."),
    )
    .with_ability(Ability::typecycling("Swamp", "{2}"))
}
