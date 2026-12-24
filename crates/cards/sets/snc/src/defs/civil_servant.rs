use crate::helpers::*;
use crate::ids::CIVIL_SERVANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Civil Servant: Whenever this creature attacks, you may tap another untapped Citizen you control. If you do, this creature gets +1/+0 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    let untapped_citizen = || {
        ObjectFilter::permanent()
            .subtype("Citizen")
            .you_control()
            .tapped(false)
            .other()
    };
    CardDefinition::creature(
        CIVIL_SERVANT,
        "Civil Servant",
        "{G}{W}",
        &["Cat", "Citizen"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 118.3: the tapping can be done only with another
            // untapped Citizen to tap.
            Effect::when(
                you_control_one(untapped_citizen()),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, untapped_citizen(), 1).named("chosen"),
                        Effect::Tap(Objects::named("chosen")),
                        Effect::Pump {
                            what: Objects::This,
                            power: Amount::Fixed(1),
                            toughness: Amount::Fixed(0),
                        },
                        Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                    ])),
                },
            ),
        )
        .with_text("Whenever this creature attacks, you may tap another untapped Citizen you control. If you do, this creature gets +1/+0 and gains lifelink until end of turn."),
    )
}
