use crate::helpers::*;
use crate::ids::MIND_CARVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mind Carver: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +1/+0. It gets +3/+1 instead as long as an opponent has eight or more cards in their graveyard.
// Equip {2}{B}
pub fn card() -> CardDefinition {
    let pt = |power: i32, toughness: i32| StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(power),
        toughness: Amount::Fixed(toughness),
    };
    CardDefinition::equipment(MIND_CARVER, "Mind Carver", "{B}", "{2}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(opponent_has_eight_in_graveyard())),
            pt(1, 0),
        ))
        .with_ability(Ability::as_long_as(
            opponent_has_eight_in_graveyard(),
            pt(3, 1),
        ))
}
