use crate::helpers::*;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// Feather: a red artifact token with "{1}, Sacrifice this token: Return
/// target Phoenix card from your graveyard to the battlefield tapped."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Feather", &[])
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().subtype("Phoenix"),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .with_text("{1}, Sacrifice Feather: Return target Phoenix card from your graveyard to the battlefield tapped."),
        )
}
