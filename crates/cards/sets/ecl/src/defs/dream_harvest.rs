use crate::ids::DREAM_HARVEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ExileUntil, Objects, PlayUntil, PlayerRef};

// Dream Harvest: Each opponent exiles cards from the top of their library until they have exiled cards with total mana value 5 or greater this way. Until end of turn, you may cast cards exiled this way without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DREAM_HARVEST, "Dream Harvest", "{5}{U/B}{U/B}").spell(
        vec![],
        // "Cards exiled this way", from every opponent: exiled with the
        // spell (rule 607.2a); a name would hold only the last
        // opponent's.
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ExileFromTopUntil {
                    player: PlayerRef::ThatPlayer,
                    until: ExileUntil::TotalManaValueAtLeast(Amount::Fixed(5)),
                    with_source: true,
                }),
            },
            Effect::MayPlay {
                what: Objects::ExiledWithThis,
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: true,
                cast_only: true,
                terms: Default::default(),
            },
        ]),
    )
}
