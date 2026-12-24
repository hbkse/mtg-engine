use crate::ids::GREENWARDEN_OF_MURASA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Greenwarden of Murasa: When this creature enters, you may return target card from your graveyard to your hand.
// When this creature dies, you may exile it. If you do, return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let in_graveyard = || TargetSpec::object(ObjectFilter::card_in_graveyard().you_own());
    CardDefinition::creature(
        GREENWARDEN_OF_MURASA,
        "Greenwarden of Murasa",
        "{4}{G}{G}",
        &["Elemental"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![in_graveyard()],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![in_graveyard()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::This),
                    // "If you do": it was exiled by this resolution.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::CountEvents {
                                event: EventFilter::new(EventKind::ZoneChange)
                                    .to(FilterZone::Exile),
                                window: Window::ThisResolution,
                            },
                            n: 1,
                        },
                        Effect::ReturnToHand(Objects::Target(0)),
                    ),
                ])),
            },
        )
        .with_text("When this creature dies, you may exile it. If you do, return target card from your graveyard to your hand."),
    )
}
