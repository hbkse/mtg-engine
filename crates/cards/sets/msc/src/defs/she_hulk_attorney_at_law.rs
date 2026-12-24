use crate::helpers::*;
use crate::ids::SHE_HULK_ATTORNEY_AT_LAW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// She-Hulk, Attorney-at-Law: Vigilance
// Power-up — {6}{G/W}: Put a +1/+1 counter on She-Hulk. Then double the number of +1/+1 counters on each creature you control. (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHE_HULK_ATTORNEY_AT_LAW,
        "She-Hulk, Attorney-at-Law",
        "{2}{G/W}",
        &["Gamma", "Advisor", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::power_up(
            vec![mana("{6}{G/W}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::DoubleCounters {
                    on: Objects::Matching(creatures_you_control()),
                    counter: Some(CounterKind::PlusOnePlusOne),
                },
            ]),
        )
        .with_text("Power-up — {6}{G/W}: Put a +1/+1 counter on She-Hulk. Then double the number of +1/+1 counters on each creature you control."),
    )
}
