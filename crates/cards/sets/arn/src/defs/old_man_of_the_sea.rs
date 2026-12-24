use crate::ids::OLD_MAN_OF_THE_SEA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Old Man of the Sea: You may choose not to untap this creature during your untap step.
// {T}: Gain control of target creature with power less than or equal to this creature's power for as long as this creature remains tapped and that creature's power remains less than or equal to this creature's power.
pub fn card() -> CardDefinition {
    let power = |of| Amount::Quantity {
        of,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        OLD_MAN_OF_THE_SEA,
        "Old Man of the Sea",
        "{1}{U}{U}",
        &["Djinn"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
            )],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::Target(0),
                    // Both halves are asked again each time: this is still
                    // tapped, and its power still covers the creature's.
                    filter: ObjectFilter::permanent().amount_for_it_at_least(
                        Amount::IfElse {
                            condition: Box::new(Condition::Matches {
                                what: Objects::This,
                                filter: ObjectFilter::permanent().tapped(true),
                            }),
                            then: Box::new(Amount::Minus(
                                Box::new(power(Objects::This)),
                                Box::new(power(Objects::Affected)),
                            )),
                            otherwise: Box::new(Amount::Fixed(-1)),
                        },
                        0,
                    ),
                },
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{T}: Gain control of target creature with power less than or equal to this creature's power for as long as this creature remains tapped and that creature's power remains less than or equal to this creature's power."),
    )
}
