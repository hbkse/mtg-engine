use crate::ids::BEAST_ERUDITE_AERIALIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Beast, Erudite Aerialist: As long as you've put one or more +1/+1 counters on Beast this turn, he has flying.
// Whenever Beast deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    let countered_by_you = EventFilter::new(EventKind::CountersPut)
        .by(Who::You)
        .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne));
    CardDefinition::creature(
        BEAST_ERUDITE_AERIALIST,
        "Beast, Erudite Aerialist",
        "{3}{G/U}",
        &["Mutant", "Scientist", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::attached_self().events_this_turn(countered_by_you, EventRole::Object),
        Keyword::Flying,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Beast deals combat damage to a player, draw a card."),
    )
}
