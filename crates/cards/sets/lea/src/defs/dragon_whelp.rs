use crate::helpers::*;
use crate::ids::DRAGON_WHELP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Dragon Whelp: Flying
// {R}: This creature gets +1/+0 until end of turn. If this ability has been activated four or more times this turn, sacrifice this creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Activations of this one ability of this object, the current one
    // included (not abilities it may gain).
    let this_ability_activated = Amount::CountEvents {
        event: EventFilter::new(EventKind::AbilityActivated).with(EventPredicate::ThisAbility),
        window: Window::ThisTurn,
    };
    CardDefinition::creature(DRAGON_WHELP, "Dragon Whelp", "{2}{R}{R}", &["Dragon"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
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
