use crate::ids::KANG_THE_CONQUEROR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Kang the Conqueror: Flying
// Power-up — {5}{U}{U}{U}: Put a +1/+1 counter on Kang. Take an extra turn after this one. During that turn, power-up abilities can't be activated. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KANG_THE_CONQUEROR,
        "Kang the Conqueror",
        "{2}{U}{U}",
        &["Human", "Villain"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(
                ManaCost::parse("{5}{U}{U}{U}").expect("a mana cost"),
            )],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![
                        StaticAbility::cant_be_activated(ObjectFilter::permanent())
                            .only_power_up_abilities(),
                    ],
                },
            ]),
        )
        .with_text("Power-up — {5}{U}{U}{U}: Put a +1/+1 counter on Kang. Take an extra turn after this one. During that turn, power-up abilities can't be activated."),
    )
}
