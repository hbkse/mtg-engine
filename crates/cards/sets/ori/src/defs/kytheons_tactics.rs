use crate::helpers::*;
use crate::ids::KYTHEONS_TACTICS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Kytheon's Tactics: Creatures you control get +2/+1 until end of turn.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, those creatures also gain vigilance until end of turn. (Attacking doesn't cause them to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KYTHEONS_TACTICS, "Kytheon's Tactics", "{1}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 1),
            // Rule 611.2c: "those creatures" are the ones the first
            // instruction affected: the same creatures you control now.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Vigilance,
                ),
            ),
        ]),
    )
}
