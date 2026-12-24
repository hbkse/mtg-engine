use crate::ids::SLAB_HAMMER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Slab Hammer: Whenever equipped creature attacks, you may return a land you control to its owner's hand. If you do, the creature gets +2/+2 until end of turn.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SLAB_HAMMER, "Slab Hammer", "{2}", "{2}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        1,
                    ).named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                    // "If you do": a land was returned by this resolution.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::CountEvents {
                                event: EventFilter::new(EventKind::ZoneChange)
                                    .to(FilterZone::Hand),
                                window: Window::ThisResolution,
                            },
                            n: 1,
                        },
                        Effect::Pump {
                            what: Objects::Triggering,
                            power: Amount::Fixed(2),
                            toughness: Amount::Fixed(2),
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever equipped creature attacks, you may return a land you control to its owner's hand. If you do, the creature gets +2/+2 until end of turn."),
    )
}
