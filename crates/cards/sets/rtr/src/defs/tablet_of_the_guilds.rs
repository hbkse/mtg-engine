use crate::ids::TABLET_OF_THE_GUILDS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tablet of the Guilds: As this artifact enters, choose two colors.
// Whenever you cast a spell, if it's at least one of the chosen colors, you gain 1 life for each of the chosen colors it is.
pub fn card() -> CardDefinition {
    let is = |second: bool| Condition::Matches {
        what: Objects::Triggering,
        filter: if second {
            ObjectFilter::spell().second_chosen_color()
        } else {
            ObjectFilter::spell().chosen_color()
        },
    };
    CardDefinition::artifact(TABLET_OF_THE_GUILDS, "Tablet of the Guilds", "{2}")
        // Rule 614.12a: two different colors.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::SecondColor))
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast(ObjectFilter::spell()),
                Condition::Any(vec![is(false), is(true)]),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::IfElse {
                        condition: Box::new(is(false)),
                        then: Box::new(Amount::IfElse {
                            condition: Box::new(is(true)),
                            then: Box::new(Amount::Fixed(2)),
                            otherwise: Box::new(Amount::Fixed(1)),
                        }),
                        // Only the second chosen color can apply (the trigger's
                        // condition holds).
                        otherwise: Box::new(Amount::Fixed(1)),
                    },
                },
            )
            .with_text("Whenever you cast a spell, if it's at least one of the chosen colors, you gain 1 life for each of the chosen colors it is."),
        )
}
