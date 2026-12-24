use crate::helpers::*;
use crate::ids::COMMAND_BRIDGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Command Bridge: This land enters tapped.
// When this land enters, sacrifice it unless you tap an untapped permanent you control.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(COMMAND_BRIDGE, "Command Bridge")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent().you_control().tapped(false),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::Tap(Objects::named("chosen")),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::Aggregate {
                                over: Objects::named("chosen"),
                                what: Aggregate::Count,
                            },
                            n: 0,
                        },
                        Effect::sacrifice(Objects::This),
                    ),
                ]),
            )
            .with_text("When this land enters, sacrifice it unless you tap an untapped permanent you control."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
