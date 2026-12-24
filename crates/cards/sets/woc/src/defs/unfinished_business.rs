use crate::helpers::*;
use crate::ids::UNFINISHED_BUSINESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unfinished Business: Return target creature card from your graveyard to the battlefield, then return up to two target Aura and/or Equipment cards from your graveyard to the battlefield attached to that creature. (If the Auras can't enchant that creature, they remain in your graveyard.)
pub fn card() -> CardDefinition {
    let attachments = || {
        ObjectFilter::card_in_graveyard()
            .you_control()
            .subtype("Aura")
            .subtype("Equipment")
    };
    CardDefinition::sorcery(UNFINISHED_BUSINESS, "Unfinished Business", "{3}{W}{W}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()),
            // Rule 115.3: a second "target".
            TargetSpec::object(attachments())
                .up_to(Amount::Fixed(2))
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("returned"),
            // Rules 303.4i / 301.5e: an Aura that can't enchant the creature
            // stays; an Equipment that can't be attached enters unattached.
            Effect::PutOntoBattlefield {
                what: Objects::Matching(attachments().among_targets()),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: Some(Objects::named("returned")),
            },
        ]),
    )
}
