use crate::helpers::*;
use crate::ids::THANOS_THE_MAD_TITAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Thanos, the Mad Titan: Deathtouch, lifelink
// Power-up — {C}{W}{U}{B}{R}{G}: Put two +1/+1 counters on Thanos. Choose odd or even. Destroy each other creature with mana value of the chosen quality. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn. Zero is even.)
pub fn card() -> CardDefinition {
    // Rule 202.3: mana value odd (1) or even (0; zero is even).
    let destroy_others = |parity: u32| {
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature()
                .other()
                .with(Predicate::ManaValueParity(parity)),
        ))
    };
    CardDefinition::creature(
        THANOS_THE_MAD_TITAN,
        "Thanos, the Mad Titan",
        "{R}{W}{B}",
        &["Eternal", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Deathtouch, Lifelink])
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(cost("{C}{W}{U}{B}{R}{G}"))],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(2),
                Effect::ChoiceOf(vec![destroy_others(1), destroy_others(0)]),
            ]),
        )
        .with_text("Power-up — {C}{W}{U}{B}{R}{G}: Put two +1/+1 counters on Thanos. Choose odd or even. Destroy each other creature with mana value of the chosen quality."),
    )
}
