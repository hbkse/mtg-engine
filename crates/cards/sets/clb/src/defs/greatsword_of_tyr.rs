use crate::helpers::*;
use crate::ids::GREATSWORD_OF_TYR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Greatsword of Tyr: Whenever equipped creature attacks, put a +1/+1 counter on it and tap up to one target creature defending player controls.
// Equip {W} ({W}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GREATSWORD_OF_TYR, "Greatsword of Tyr", "{1}{W}", "{W}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![
                TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )
                .optional(),
            ],
            Effect::seq(vec![
                plus_one_counter(Objects::Triggering),
                Effect::Tap(Objects::Target(0)),
            ]),
        )
        .with_text("Whenever equipped creature attacks, put a +1/+1 counter on it and tap up to one target creature defending player controls."),
    )
}
