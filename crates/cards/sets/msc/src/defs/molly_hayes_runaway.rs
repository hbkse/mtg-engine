use crate::helpers::*;
use crate::ids::MOLLY_HAYES_RUNAWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};

// Molly Hayes, Runaway: Power-up — {5}{R}: Put two +1/+1 counters on Molly Hayes. Exile the top card of your library. Until the end of your next turn, you may play that card. (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLLY_HAYES_RUNAWAY,
        "Molly Hayes, Runaway",
        "{2}{R}",
        &["Mutant", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::power_up(
            vec![mana("{5}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(2),
                may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
            ]),
        )
        .with_text("Power-up — {5}{R}: Put two +1/+1 counters on Molly Hayes. Exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
}
