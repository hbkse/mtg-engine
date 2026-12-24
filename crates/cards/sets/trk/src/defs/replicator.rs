use crate::helpers::*;
use crate::ids::REPLICATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Replicator: When this artifact enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {2}, {T}: Create a tapped token that's a copy of target token you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REPLICATOR, "Replicator", "{2}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("trk", token_ids::FOOD), 1))
                .with_text("When this artifact enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().token(true).you_control())],
                token_copy(Objects::Target(0), Default::default()).tapped(),
            )
            .with_text("{2}, {T}: Create a tapped token that's a copy of target token you control."),
        )
}
