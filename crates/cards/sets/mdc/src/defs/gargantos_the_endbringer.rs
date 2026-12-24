use crate::ids::GARGANTOS_THE_ENDBRINGER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gargantos, the Endbringer: Deathtouch
// Gargantos enters with three +1/+1 counters on him.
// At the beginning of your upkeep, double the number of +1/+1 counters on Gargantos.
// Whenever Gargantos deals combat damage to an opponent, he deals that much damage to each other opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARGANTOS_THE_ENDBRINGER,
        "Gargantos, the Endbringer",
        "{2}{B}{G}",
        &["Elder", "God", "Horror"],
        0,
        0,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DoubleCounters {
                on: Objects::This,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("At the beginning of your upkeep, double the number of +1/+1 counters on Gargantos."),
    )
    // A two-player game has no other opponent: the ability triggers and
    // deals damage to nobody.
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::seq(vec![]),
        )
        .with_text("Whenever Gargantos deals combat damage to an opponent, he deals that much damage to each other opponent."),
    )
}
