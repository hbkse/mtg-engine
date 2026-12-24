use crate::helpers::*;
use crate::ids::DECREE_OF_SILENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Decree of Silence: Whenever an opponent casts a spell, counter that spell and put a depletion counter on this enchantment. If there are three or more depletion counters on this enchantment, sacrifice it.
// Cycling {4}{U}{U} ({4}{U}{U}, Discard this card: Draw a card.)
// When you cycle this card, you may counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DECREE_OF_SILENCE, "Decree of Silence", "{6}{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Opponent, ObjectFilter::spell()),
                vec![],
                Effect::seq(vec![
                    Effect::counter(Objects::Triggering),
                    put_counters(Objects::This, depletion(), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: counters_on_this(depletion()),
                            n: 3,
                        },
                        Effect::sacrifice(Objects::This),
                    ),
                ]),
            )
            .with_text("Whenever an opponent casts a spell, counter that spell and put a depletion counter on this enchantment. If there are three or more depletion counters on this enchantment, sacrifice it."),
        )
        .with_ability(Ability::cycling("{4}{U}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::spell()],
                may(Effect::counter(0)),
            )
            .with_text("When you cycle this card, you may counter target spell."),
        )
}
