use crate::helpers::*;
use crate::ids::THUNDER_LASSO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Thunder Lasso: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +1/+1.
// Whenever equipped creature attacks, tap target creature defending player controls.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THUNDER_LASSO, "Thunder Lasso", "{2}{W}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Whenever equipped creature attacks, tap target creature defending player controls."),
        )
}
