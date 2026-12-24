use crate::helpers::*;
use crate::ids::MISS_HIGHWATER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Miss Highwater: Menace
// Whenever Miss Highwater deals combat damage to a player who doesn't have a contract counter, they may discard their hand. If they do, they draw seven cards and get a contract counter. For as long as they have a contract counter, when they lose the game, for each artifact and creature they controlled, create a token that's a copy of it.
// With two players the game is over as soon as one of them loses (rule 104.2a), so what a contract counter does when they lose does nothing. The counter itself matters: a player who has one doesn't trigger the ability.
pub fn card() -> CardDefinition {
    // "A player who doesn't have a contract counter" is part of the trigger event (rule 603.2): one trigger for each player it can be.
    let hits = |who: Who, player: PlayerRef| Trigger::While {
        trigger: Box::new(Trigger::deals_damage(
            ObjectFilter::attached_self(),
            Some(true),
            DamageRecipient::Player(who),
        )),
        condition: Condition::AmountEquals {
            amount: Amount::PlayerCounters(player, named("contract")),
            n: 0,
        },
    };
    CardDefinition::creature(
        MISS_HIGHWATER,
        "Miss Highwater",
        "{2}{B}{B}",
        &["Demon", "Advisor"],
        5,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                hits(Who::Opponent, PlayerRef::EachOpponent),
                hits(Who::You, PlayerRef::Controller),
            ]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: None,
                    }),
                    payable: None,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Triggering,
                        count: Amount::Fixed(7),
                    },
                    Effect::player_counters(PlayerRef::Triggering, named("contract"), 1),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Miss Highwater deals combat damage to a player who doesn't have a contract counter, they may discard their hand. If they do, they draw seven cards and get a contract counter. For as long as they have a contract counter, when they lose the game, for each artifact and creature they controlled, create a token that's a copy of it."),
    )
}
