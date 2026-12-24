use crate::ids::EVERYBODY_LIVES;
use mtg_engine_core::ability::{Ability, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Everybody Lives!: All creatures gain hexproof and indestructible until end of turn. Players gain hexproof until end of turn. Players can't lose life this turn and players can't lose the game or win the game this turn.
pub fn card() -> CardDefinition {
    let creatures = || Objects::Matching(ObjectFilter::creature());
    CardDefinition::instant(EVERYBODY_LIVES, "Everybody Lives!", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(creatures(), Keyword::Hexproof),
            Effect::gain_keyword(creatures(), Keyword::Indestructible),
            Effect::player_gets(
                PlayerRef::EachPlayer,
                StaticAbility::you_have(Ability::Keyword(Keyword::Hexproof)),
            ),
            Effect::this_turn_only(StaticAbility::Cant(vec![
                ProposedEvent::life_lost(Who::Any),
                ProposedEvent::LoseGame { who: Who::Any },
                ProposedEvent::WinGame { who: Who::Any },
            ])),
        ]),
    )
}
