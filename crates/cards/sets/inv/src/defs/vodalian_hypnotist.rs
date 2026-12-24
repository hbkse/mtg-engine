use crate::helpers::*;
use crate::ids::VODALIAN_HYPNOTIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Vodalian Hypnotist: {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_HYPNOTIST,
        "Vodalian Hypnotist",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("{2}{B}, {T}: Target player discards a card. Activate only as a sorcery."),
    )
}
