use crate::helpers::*;
use crate::ids::BREACH_THE_MULTIVERSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Breach the Multiverse: Each player mills ten cards. For each player, choose a creature or planeswalker card in that player's graveyard. Put those cards onto the battlefield under your control. Then each creature you control becomes a Phyrexian in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BREACH_THE_MULTIVERSE, "Breach the Multiverse", "{5}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(10),
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .controlled_by_that_player(),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: Some(PlayerRef::Controller),
                attached_to: None,
            },
            // Rule 205.1b: in addition to its other types, with no duration.
            Effect::Continuous {
                what: Objects::Matching(creatures_you_control()),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_subtypes: strings(&["Phyrexian"]),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ]),
    )
}
