use crate::ids::WILDFIRE_DEVILS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wildfire Devils: When this creature enters and at the beginning of your upkeep, choose a player at random. That player exiles an instant or sorcery card from their graveyard. Copy that card. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    // "Choose a player at random. That player exiles an instant or sorcery
    // card from their graveyard."
    let exiles = |player: PlayerRef| {
        (
            Condition::All(vec![]),
            Effect::ChooseCards {
                chooser: player,
                from: CardSource::GraveyardOf(player),
                filter: ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
    };
    CardDefinition::creature(WILDFIRE_DEVILS, "Wildfire Devils", "{3}{R}", &["Devil"], 4, 2)
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
            vec![],
            Effect::seq(vec![
                // Rule 608.2d: each player is as likely.
                Effect::AtRandom(vec![
                    exiles(PlayerRef::Controller),
                    exiles(PlayerRef::EachOpponent),
                ])
                .named("exiled"),
                Effect::cast_copy_of(Objects::named("exiled"), true),
            ]),
        )
        .with_text("When this creature enters and at the beginning of your upkeep, choose a player at random. That player exiles an instant or sorcery card from their graveyard. Copy that card. You may cast the copy without paying its mana cost."),
    )
}
