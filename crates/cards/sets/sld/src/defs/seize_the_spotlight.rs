use crate::helpers::*;
use crate::ids::SEIZE_THE_SPOTLIGHT;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Seize the Spotlight: Each opponent chooses fame or fortune. For each player who chose fame, gain control of a creature that player controls until end of turn. Untap those creatures and they gain haste until end of turn. For each player who chose fortune, you draw a card and create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEIZE_THE_SPOTLIGHT, "Seize the Spotlight", "{2}{R}").spell(
        vec![],
        Effect::ChosenBy {
            chooser: PlayerRef::EachOpponent,
            effect: Box::new(Effect::ChoiceOf(vec![
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, opponents_creatures(), 1)
                        .named("chosen"),
                    Effect::GainControl {
                        what: Objects::named("chosen"),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::named("chosen")),
                    Effect::gain_keyword(Objects::named("chosen"), Keyword::Haste),
                ])
                .worded("Fame"),
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::create_tokens(token("ncc", token_ids::TREASURE), 1),
                ])
                .worded("Fortune"),
            ])),
        },
    )
}
