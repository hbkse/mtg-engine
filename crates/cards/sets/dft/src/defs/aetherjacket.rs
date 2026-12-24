use crate::helpers::*;
use crate::ids::AETHERJACKET;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aetherjacket: Flying, vigilance
// {2}, {T}, Sacrifice this creature: Destroy another target artifact. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AETHERJACKET, "Aetherjacket", "{3}", &["Thopter"], 2, 1)
        .also_type(Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(Artifact).other(),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{2}, {T}, Sacrifice this creature: Destroy another target artifact. Activate only as a sorcery."),
        )
}
