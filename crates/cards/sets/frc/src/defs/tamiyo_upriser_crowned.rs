use crate::helpers::*;
use crate::ids::TAMIYO_UPRISER_CROWNED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Tamiyo, Upriser Crowned: Flying, double strike, haste
// When Tamiyo enters, you become the monarch.
// Whenever one or more creatures deal combat damage to you while you're the monarch, tap those creatures and put a stun counter on each of them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAMIYO_UPRISER_CROWNED,
        "Tamiyo, Upriser Crowned",
        "{4}{R}{W}",
        &["Moonfolk", "Warrior"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::DoubleStrike, Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When Tamiyo enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2: the monarch as the damage is dealt, whoever it is
            // once this resolves.
            Trigger::While {
                trigger: Box::new(Trigger::On(
                    EventFilter::new(EventKind::RecipientDealtDamage)
                        .by(Who::You)
                        .with(EventPredicate::Combat(true))
                        .source(ObjectFilter::creature()),
                )),
                condition: Condition::you_are_the_monarch(),
            },
            vec![],
            tap_and_stun(Objects::named("them")),
        )
        .with_text("Whenever one or more creatures deal combat damage to you while you're the monarch, tap those creatures and put a stun counter on each of them."),
    )
}
