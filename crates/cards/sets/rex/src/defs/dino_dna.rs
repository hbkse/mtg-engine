use crate::helpers::*;
use crate::ids::DINO_DNA;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dino DNA: Imprint — {1}, {T}: Exile target creature card from a graveyard. Activate only as a sorcery.
// {6}: Create a token that's a copy of target creature card exiled with this artifact, except it's a 6/6 green Dinosaur creature with trample. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DINO_DNA, "Dino DNA", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .activate_only_as_sorcery()
            .with_text("Imprint — {1}, {T}: Exile target creature card from a graveyard. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{6}")],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_exile()
                        .with_type(CardType::Creature)
                        .exiled_with_source(),
                )],
                token_copy(
                    Objects::Target(0),
                    // Rule 707.9b.
                    CopyExceptions {
                        power_toughness: Some((6, 6)),
                        set_colors: Some(vec![Color::Green]),
                        set_types: Some(vec![CardType::Creature]),
                        set_subtypes: Some(strings(&["Dinosaur"])),
                        add_abilities: vec![Ability::Keyword(Keyword::Trample)],
                        ..Default::default()
                    },
                ),
            )
            .activate_only_as_sorcery()
            .with_text("{6}: Create a token that's a copy of target creature card exiled with this artifact, except it's a 6/6 green Dinosaur creature with trample. Activate only as a sorcery."),
        )
}
