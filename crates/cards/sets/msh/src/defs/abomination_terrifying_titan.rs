use crate::helpers::*;
use crate::ids::ABOMINATION_TERRIFYING_TITAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Abomination, Terrifying Titan: Trample
// Power-up — {5}{R/G}{R/G}: Put a +1/+1 counter on Abomination. He fights up to one target creature an opponent controls. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABOMINATION_TERRIFYING_TITAN,
        "Abomination, Terrifying Titan",
        "{3}{R/G}",
        &["Gamma", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::power_up(
            vec![mana("{5}{R/G}{R/G}")],
            vec![TargetSpec::object(opponents_creature()).optional()],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
            ]),
        )
        .with_text("Power-up — {5}{R/G}{R/G}: Put a +1/+1 counter on Abomination. He fights up to one target creature an opponent controls."),
    )
}
