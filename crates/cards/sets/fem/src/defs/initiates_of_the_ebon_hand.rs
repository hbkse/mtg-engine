use crate::helpers::*;
use crate::ids::INITIATES_OF_THE_EBON_HAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::ManaType;

// Initiates of the Ebon Hand: {1}: Add {B}. If this ability has been activated four or more times this turn, sacrifice this creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Rule 605.3b: a mana ability resolving at once; the resolutions of
    // this ability counted so far are the earlier activations (this one's
    // is recorded once it has resolved), so three before it make this the
    // fourth.
    let earlier_activations = Amount::CountEvents {
        event: EventFilter::new(EventKind::ManaAbilityResolved).with(EventPredicate::ThisAbility),
        window: Window::ThisTurn,
    };
    CardDefinition::creature(
        INITIATES_OF_THE_EBON_HAND,
        "Initiates of the Ebon Hand",
        "{B}",
        &["Cleric"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![mana("{1}")],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: earlier_activations,
                    n: 3,
                },
                at_next_end_step(Effect::sacrifice(Objects::This)),
            ),
        ]),
    ))
}
