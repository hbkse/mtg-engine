use crate::helpers::*;
use crate::ids::NALATHNI_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Nalathni Dragon: Flying; banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// {R}: This creature gets +1/+0 until end of turn. If this ability has been activated four or more times this turn, sacrifice this creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Activations of this one ability of this object, the current one
    // included (not abilities it may gain).
    let this_ability_activated = Amount::CountEvents {
        event: EventFilter::new(EventKind::AbilityActivated).with(EventPredicate::ThisAbility),
        window: Window::ThisTurn,
    };
    CardDefinition::creature(
        NALATHNI_DRAGON,
        "Nalathni Dragon",
        "{2}{R}{R}",
        &["Dragon"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Banding])
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: this_ability_activated,
                        n: 4,
                    },
                    at_next_end_step(Effect::sacrifice(Objects::This)),
                ),
            ]),
        )
        .with_text("{R}: This creature gets +1/+0 until end of turn. If this ability has been activated four or more times this turn, sacrifice this creature at the beginning of the next end step."),
    )
}
