use crate::helpers::*;
use crate::ids::SPELLKEEPER_WEIRD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spellkeeper Weird: {2}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLKEEPER_WEIRD,
        "Spellkeeper Weird",
        "{2}{U}",
        &["Weird"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{2}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to your hand."),
    )
}
