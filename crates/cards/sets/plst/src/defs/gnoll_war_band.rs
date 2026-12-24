use crate::ids::GNOLL_WAR_BAND;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};

// Gnoll War Band: This spell costs {1} less to cast for each opponent who was dealt damage this turn.
// Menace
// Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GNOLL_WAR_BAND, "Gnoll War Band", "{5}{R}", &["Gnoll"], 5, 5)
        .with_ability(Ability::CostsLessBy(Amount::CountPlayers {
            players: PlayerRef::EachOpponent,
            // Two players: the one opponent.
            condition: Box::new(Condition::Happened {
                event: EventFilter::player_dealt_damage(Who::Opponent, None),
                window: Window::ThisTurn,
            }),
        }))
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::myriad())
}
