use crate::helpers::*;
use crate::ids::SEASON_OF_THE_BURROW;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Season of the Burrow: Choose up to five {P} worth of modes. You may choose the same mode more than once.
// {P} — Create a 1/1 white Rabbit creature token.
// {P}{P} — Exile target nonland permanent. Its controller draws a card.
// {P}{P}{P} — Return target permanent card with mana value 3 or less from your graveyard to the battlefield with an indestructible counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEASON_OF_THE_BURROW, "Season of the Burrow", "{3}{W}{W}")
        .pawprint_modes(
            5,
            vec![
                (
                    1,
                    vec![],
                    Effect::create_tokens(token("blb", token_ids::RABBIT), 1),
                ),
                (
                    2,
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)),
                        // "Its controller": as it last existed (608.2h).
                        Effect::DrawCards {
                            player: PlayerRef::ControllerOfTarget(0),
                            count: Amount::Fixed(1),
                        },
                    ]),
                ),
                (
                    3,
                    vec![TargetSpec::object(
                        permanent_card(FilterZone::Graveyard)
                            .you_own()
                            .max_mana_value(3),
                    )],
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![(named("indestructible"), Amount::Fixed(1))],
                        under: None,
                        attached_to: None,
                    },
                ),
            ],
        )
}
