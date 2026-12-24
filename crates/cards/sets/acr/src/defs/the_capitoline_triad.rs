use crate::helpers::*;
use crate::ids::THE_CAPITOLINE_TRIAD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// The Capitoline Triad: Those Who Came Before — This spell costs {1} less to cast for each historic card in your graveyard. (Artifacts, legendaries, and Sagas are historic.)
// Exile any number of historic cards from your graveyard with total mana value 30 or greater: You get an emblem with "Creatures you control have base power and toughness 9/9."
pub fn card() -> CardDefinition {
    let historic_cards = || ObjectFilter::card_in_graveyard().you_own().historic();
    CardDefinition::creature(
        THE_CAPITOLINE_TRIAD,
        "The Capitoline Triad",
        "{10}",
        &["God", "Artificer"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(historic_cards()),
        condition: None,
    })
    .with_ability(
        Ability::activated(
            vec![Cost::ExileAnyNumber {
                filter: historic_cards(),
                together: vec![Together::TotalManaValueAtLeast(Amount::Fixed(30))],
            }],
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::SetCharacteristics {
                    filter: creatures_you_control(),
                    changes: CharacteristicChanges {
                        set_base_pt: Some((9, 9)),
                        ..Default::default()
                    },
                })],
            },
        )
        .with_text("Exile any number of historic cards from your graveyard with total mana value 30 or greater: You get an emblem with \"Creatures you control have base power and toughness 9/9.\""),
    )
}
