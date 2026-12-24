use crate::helpers::*;
use crate::ids::ALCHEMAX_SLAYER_BOTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Alchemax Slayer-Bots: When this creature enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALCHEMAX_SLAYER_BOTS,
        "Alchemax Slayer-Bots",
        "{2}{U}",
        &["Robot", "Villain"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target creature an opponent controls and put a stun counter on it."),
    )
}
