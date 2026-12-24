use crate::helpers::*;
use crate::ids::BOUNTY_OF_THE_LUXA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Bounty of the Luxa: At the beginning of your first main phase, remove all flood counters from this enchantment. If no counters were removed this way, put a flood counter on this enchantment and draw a card. Otherwise, add {C}{G}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BOUNTY_OF_THE_LUXA, "Bounty of the Luxa", "{2}{G}{U}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::RemoveAllCounters(Objects::This).named("counters"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::produce(ManaProduce::Fixed(vec![
                        ManaType::Colorless,
                        ManaType::Green,
                        ManaType::Blue,
                    ])),
                    Effect::seq(vec![
                        put_counters(Objects::This, named("flood"), 1),
                        Effect::draw(1),
                    ]),
                ),
            ]),
        )
        .with_text("At the beginning of your first main phase, remove all flood counters from this enchantment. If no counters were removed this way, put a flood counter on this enchantment and draw a card. Otherwise, add {C}{G}{U}."),
    )
}
