use crate::helpers::*;
use crate::ids::PATH_OF_THE_SCHEMER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Path of the Schemer: Each player mills two cards. Then you put a creature card from a graveyard onto the battlefield under your control. It's an artifact in addition to its other types.
// Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos ensues.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATH_OF_THE_SCHEMER, "Path of the Schemer", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                1,
            )
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            // Rule 205.1b: in addition to its other types, with no duration.
            Effect::Continuous {
                what: Objects::named("entered"),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Artifact],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
            will_of_the_planeswalkers(),
        ]),
    )
}
