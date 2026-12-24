use crate::helpers::*;
use crate::ids::NAZAR_THE_VELVET_FANG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nazar, the Velvet Fang: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever you gain life, put a feeding counter on Nazar.
// Whenever Nazar attacks, you may remove three feeding counters from it. If you do, you draw three cards and you lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAZAR_THE_VELVET_FANG,
        "Nazar, the Velvet Fang",
        "{3}{B}",
        &["Vampire", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            put_counters(Objects::This, named("feeding"), 1),
        )
        .with_text("Whenever you gain life, put a feeding counter on Nazar."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Only possible with three, and with Nazar still on the
            // battlefield (its ruling).
            Effect::when(
                one_exists(
                    ObjectFilter::attached_self().with_counters_at_least(named("feeding"), 3),
                ),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: named("feeding"),
                            count: Amount::Fixed(3),
                        },
                        Effect::draw(3),
                        lose(3, PlayerRef::Controller),
                    ])),
                },
            ),
        )
        .with_text("Whenever Nazar attacks, you may remove three feeding counters from it. If you do, you draw three cards and you lose 3 life."),
    )
}
