use crate::helpers::*;
use crate::ids::SHURIS_FABRICATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shuri's Fabricator: When this artifact enters, create two tapped Vibranium tokens. (They're artifacts with indestructible and "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// {6}, {T}: Return target artifact card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery. (If a permanent with a finality counter on it would be put into a graveyard, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHURIS_FABRICATOR, "Shuri's Fabricator", "{4}")
        .with_ability(
            Ability::when_enters(
                Effect::create_tokens(token("msc", token_ids::VIBRANIUM), 2).tapped(),
            )
            .with_text("When this artifact enters, create two tapped Vibranium tokens."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{6}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Artifact)
                        .you_own(),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    // Rule 122.1h.
                    counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("{6}, {T}: Return target artifact card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery."),
        )
}
