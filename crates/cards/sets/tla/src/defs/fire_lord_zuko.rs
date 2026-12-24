use crate::helpers::{creatures_you_control, plus_one_counter_on};
use crate::ids::FIRE_LORD_ZUKO;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fire Lord Zuko: Firebending X, where X is Fire Lord Zuko's power. (Whenever this creature attacks, add X {R}. This mana lasts until end of combat.)
// Whenever you cast a spell from exile and whenever a permanent you control enters from exile, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_LORD_ZUKO,
        "Fire Lord Zuko",
        "{R}{W}{B}",
        &["Human", "Noble", "Ally"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::firebending_x(Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::cast(Who::You, ObjectFilter::spell()).from(FilterZone::Exile),
                ),
                Trigger::On(
                    EventFilter::enters(ObjectFilter::permanent().you_control())
                        .from(FilterZone::Exile),
                ),
            ]),
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control())),
        )
        .with_text("Whenever you cast a spell from exile and whenever a permanent you control enters from exile, put a +1/+1 counter on each creature you control."),
    )
}
