use crate::helpers::*;
use crate::ids::MAGMAKIN_ARTILLERIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Magmakin Artillerist: Whenever you discard one or more cards, this creature deals that much damage to each opponent.
// Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)
// When you cycle this card, it deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGMAKIN_ARTILLERIST,
        "Magmakin Artillerist",
        "{2}{R}",
        &["Elemental", "Pirate"],
        1,
        4,
    )
    .with_ability(
        // Rule 603.2c: one trigger for the cards discarded together.
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You).object(ObjectFilter::in_zone(FilterZone::Any)),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever you discard one or more cards, this creature deals that much damage to each opponent."),
    )
    .with_ability(Ability::cycling("{1}{R}"))
    .with_ability(
        Ability::triggered(Trigger::CycleThis, vec![], damage_each_opponent(1))
            .with_text("When you cycle this card, it deals 1 damage to each opponent."),
    )
}
