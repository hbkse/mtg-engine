use crate::helpers::*;
use crate::ids::SHANG_CHI_MARTIAL_MENTOR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Shang-Chi, Martial Mentor: If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1 counters are put on that creature instead.
// Power-up — {5}{G}{G}: Put three +1/+1 counters on Shang-Chi. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHANG_CHI_MARTIAL_MENTOR,
        "Shang-Chi, Martial Mentor",
        "{3}{G}{G}",
        &["Human", "Warrior", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            creatures_you_control(),
            Some(CounterKind::PlusOnePlusOne),
            Who::Any,
        ),
        instead: Instead::Double,
    }))
    .with_ability(
        Ability::power_up(
            vec![mana("{5}{G}{G}")],
            vec![],
            Effect::plus_one_counters_on_self(3),
        )
        .with_text("Power-up — {5}{G}{G}: Put three +1/+1 counters on Shang-Chi."),
    )
}
