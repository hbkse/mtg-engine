use crate::ids::STEP_BETWEEN_WORLDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Step Between Worlds: Each player may shuffle their hand and graveyard into their library. Each player who does draws seven cards. Exile Step Between Worlds.
// Plot {4}{U}{U} (You may pay {4}{U}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STEP_BETWEEN_WORLDS, "Step Between Worlds", "{3}{U}{U}")
        .with_ability(Ability::plot("{4}{U}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::EachPlayerMay {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::ForEachPlayer {
                            players: PlayerRef::EachWhoDoes,
                            effect: Box::new(Effect::PutIntoLibrary {
                                what: Objects::Matching(
                                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                                        ObjectFilter::card_in_hand()
                                            .owned_by(ControllerFilter::ThatPlayer),
                                        ObjectFilter::card_in_graveyard()
                                            .owned_by(ControllerFilter::ThatPlayer),
                                    ]),
                                ),
                                position: LibraryPosition::Shuffled,
                            }),
                        },
                        Effect::DrawCards {
                            player: PlayerRef::EachWhoDoes,
                            count: Amount::Fixed(7),
                        },
                    ])),
                },
                Effect::exile(Objects::This),
            ]),
        )
}
