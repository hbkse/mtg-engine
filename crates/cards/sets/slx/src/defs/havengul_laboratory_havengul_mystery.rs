use crate::helpers::*;
use crate::ids::HAVENGUL_LABORATORY_HAVENGUL_MYSTERY;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Havengul Laboratory: {T}: Add {C}.
// {4}, {T}: Investigate. (Create a colorless Clue artifact token with "{2}, Sacrifice this artifact: Draw a card.")
// At the beginning of your end step, if you sacrificed three or more Clues this turn, transform Havengul Laboratory.
// Havengul Mystery: When this land transforms into Havengul Mystery, return target creature card from your graveyard to the battlefield.
// When the creature put onto the battlefield with Havengul Mystery leaves the battlefield, transform Havengul Mystery.
// {T}, Pay 1 life: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(HAVENGUL_LABORATORY_HAVENGUL_MYSTERY, "Havengul Laboratory")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(vec![mana("{4}"), Cost::Tap], vec![], Effect::investigate())
                .with_text("{4}, {T}: Investigate."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::Sacrificed)
                            .by(Who::You)
                            .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
                        window: Window::ThisTurn,
                    },
                    n: 3,
                },
                vec![],
                Effect::Transform(Objects::This),
            )
            .with_text("At the beginning of your end step, if you sacrificed three or more Clues this turn, transform Havengul Laboratory."),
        )
        .with_back_face(
            CardDefinition::land(HAVENGUL_LABORATORY_HAVENGUL_MYSTERY, "Havengul Mystery")
                .legendary()
                .with_ability(
                    Ability::triggered(
                        Trigger::transforms_into_this(),
                        vec![TargetSpec::object(creature_card_in_your_graveyard())],
                        Effect::seq(vec![
                            Effect::put_onto_battlefield(Objects::Target(0)).named("returned"),
                            // Rule 607.2: "the creature put onto the
                            // battlefield with Havengul Mystery".
                            Effect::Link(Objects::named("returned")),
                        ]),
                    )
                    .with_text("When this land transforms into Havengul Mystery, return target creature card from your graveyard to the battlefield."),
                )
                .with_ability(
                    Ability::triggered(
                        Trigger::leaves_battlefield(ObjectFilter::permanent().linked_to_source()),
                        vec![],
                        Effect::Transform(Objects::This),
                    )
                    .with_text("When the creature put onto the battlefield with Havengul Mystery leaves the battlefield, transform Havengul Mystery."),
                )
                .with_ability(mana_ability(
                    vec![Cost::Tap, Cost::PayLife(1)],
                    Effect::add_mana(ManaType::Black),
                )),
        )
}
