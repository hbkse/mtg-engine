use crate::helpers::*;
use crate::ids::BATTLEMAGES_BRACERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
// Battlemage's Bracers: Equipped creature has haste.
// Whenever an ability of equipped creature is activated, if it isn't a mana ability, you may pay {1}. If you do, copy that ability. You may choose new targets for the copy.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BATTLEMAGES_BRACERS, "Battlemage's Bracers", "{2}{R}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
        .with_ability(
            // Rule 605.1a: mana abilities don't trigger it (no activation
            // event).
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::Any)
                        .with(EventPredicate::Source(ObjectFilter::attached())),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever an ability of equipped creature is activated, if it isn't a mana ability, you may pay {1}. If you do, copy that ability. You may choose new targets for the copy."),
        )
}
