use crate::ids::RIGO_STREETWISE_MENTOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Rigo, Streetwise Mentor: Rigo enters with a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Whenever you attack a player or planeswalker with one or more creatures with power 1 or less, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIGO_STREETWISE_MENTOR,
        "Rigo, Streetwise Mentor",
        "{G/W}{W}{W/U}",
        &["Cat", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::shield(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        // Rule 508.1b: a battle doesn't count as "a player or planeswalker".
        Ability::triggered(
            Trigger::attack_with(
                Who::You,
                ObjectFilter::creature()
                    .max_power(1)
                    .with(Predicate::AttackingPlayer {
                        player: ControllerFilter::Opponent,
                        or_planeswalker: true,
                    }),
                1,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you attack a player or planeswalker with one or more creatures with power 1 or less, draw a card."),
    )
}
