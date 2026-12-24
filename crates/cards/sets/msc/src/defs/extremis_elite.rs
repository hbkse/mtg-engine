use crate::helpers::*;
use crate::ids::EXTREMIS_ELITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Extremis Elite: Power-up — {4}{R}: Put two +1/+1 counters on this creature. It deals 1 damage to any target. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXTREMIS_ELITE, "Extremis Elite", "{1}{R}", &["Human", "Mercenary", "Villain"], 2, 2)
    .with_ability(
        Ability::power_up(
            vec![mana("{4}{R}")],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(2),
                Effect::damage(1, 0),
            ]),
        )
        .with_text("Power-up — {4}{R}: Put two +1/+1 counters on this creature. It deals 1 damage to any target."),
    )
}
