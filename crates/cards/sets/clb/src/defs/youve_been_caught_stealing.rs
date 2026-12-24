use crate::helpers::*;
use crate::ids::YOUVE_BEEN_CAUGHT_STEALING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// You've Been Caught Stealing: Choose one —
// • Threaten the Merchant — Each creature blocks this turn if able.
// • Bribe the Guards — You create a Treasure token for each opponent who was dealt damage this turn. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        YOUVE_BEEN_CAUGHT_STEALING,
        "You've Been Caught Stealing",
        "{1}{R}",
    )
    .modal(vec![
        (
            vec![],
            // Rules 509.1c / 611.2c: a requirement for the turn, so it's
            // about creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature(),
                restriction: Restriction::BlocksIfAble,
            })]),
        ),
        (
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("clb", token_ids::TREASURE),
                Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::happened_this_turn(
                        EventFilter::player_dealt_damage(Who::Any, None)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                    )),
                },
            ),
        ),
    ])
}
