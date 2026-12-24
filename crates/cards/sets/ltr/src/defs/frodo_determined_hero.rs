use crate::helpers::*;
use crate::ids::FRODO_DETERMINED_HERO;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Frodo, Determined Hero: Whenever Frodo enters or attacks, you may attach target Equipment you control with mana value 2 or 3 to Frodo.
// During your turn, prevent all damage that would be dealt to Frodo.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRODO_DETERMINED_HERO, "Frodo, Determined Hero", "{1}{W}", &["Halfling", "Warrior"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .subtype("Equipment")
                        .you_control()
                        .min_mana_value(2)
                        .max_mana_value(3),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::Target(0),
                        to: Objects::This,
                    }),
                },
            )
            .with_text("Whenever Frodo enters or attacks, you may attach target Equipment you control with mana value 2 or 3 to Frodo."),
        )
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::Prevent {
                combat: None,
                to: Some(ObjectFilter::attached_self()),
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            },
        ))
}
