use crate::helpers::*;
use crate::ids::KIRK_ENTERPRISING_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects, PlayUntil};

// Kirk, Enterprising Captain: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever Kirk attacks while creatures you control have total power 8 or greater, exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KIRK_ENTERPRISING_CAPTAIN, "Kirk, Enterprising Captain", "{3}{R}", &["Human", "Officer"], 4, 3)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                // Judged as attackers are declared, not as it resolves.
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(creatures_you_control()),
                            what: Aggregate::TotalPower,
                        },
                        n: 8,
                    },
                },
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("Whenever Kirk attacks while creatures you control have total power 8 or greater, exile the top card of your library. You may play that card this turn."),
        )
}
