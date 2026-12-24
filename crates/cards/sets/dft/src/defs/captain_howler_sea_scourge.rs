use crate::ids::CAPTAIN_HOWLER_SEA_SCOURGE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Captain Howler, Sea Scourge: Ward—{2}, Pay 2 life.
// Whenever you discard one or more cards, target creature gets +2/+0 until end of turn for each card discarded this way. Whenever that creature deals combat damage to a player this turn, you draw a card.
pub fn card() -> CardDefinition {
    // "That creature" is fixed as the delayed trigger is created (603.7c).
    let that_creature = ObjectFilter::creature().with(Predicate::IsTarget(0));
    CardDefinition::creature(
        CAPTAIN_HOWLER_SEA_SCOURGE,
        "Captain Howler, Sea Scourge",
        "{2}{U}{R}",
        &["Shark", "Pirate"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 2))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: one trigger for the cards discarded together.
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You).object(ObjectFilter::in_zone(FilterZone::Any)),
            ),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Scaled(Box::new(Amount::EventAmount), 2),
                    toughness: Amount::Fixed(0),
                },
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                        that_creature,
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ))),
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever you discard one or more cards, target creature gets +2/+0 until end of turn for each card discarded this way. Whenever that creature deals combat damage to a player this turn, you draw a card."),
    )
}
