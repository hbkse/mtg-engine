use crate::ids::ALPHARAEL_STONECHOSEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};

// Alpharael, Stonechosen: Ward—Discard a card at random.
// Void — Whenever Alpharael attacks, if a nonland permanent left the battlefield this turn or a spell was warped this turn, defending player loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALPHARAEL_STONECHOSEN,
        "Alpharael, Stonechosen",
        "{3}{B}{B}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        ResolutionCost::DiscardAtRandom { count: 1 },
        "Discard a card at random.",
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::void(),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::DefendingPlayer,
                amount: Amount::Half {
                    of: Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
                    round_up: true,
                },
            },
        )
        .with_text("Void — Whenever Alpharael attacks, if a nonland permanent left the battlefield this turn or a spell was warped this turn, defending player loses half their life, rounded up."),
    )
}
