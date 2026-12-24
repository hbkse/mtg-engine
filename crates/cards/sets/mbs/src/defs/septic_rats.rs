use crate::ids::SEPTIC_RATS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Septic Rats: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Whenever this creature attacks, if defending player is poisoned, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEPTIC_RATS,
        "Septic Rats",
        "{1}{B}{B}",
        &["Phyrexian", "Rat"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            // Two players: the defending player is the opponent (rule 702.90b:
            // poisoned means one or more poison counters).
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::poison_counters(PlayerRef::ThatPlayer),
                    n: 1,
                }),
            },
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever this creature attacks, if defending player is poisoned, it gets +1/+1 until end of turn."),
    )
}
