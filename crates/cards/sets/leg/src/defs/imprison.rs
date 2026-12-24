use crate::helpers::*;
use crate::ids::IMPRISON;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Imprison: Enchant creature
// Whenever a player activates an ability of enchanted creature with {T} in its activation cost that isn't a mana ability, you may pay {1}. If you do, counter that ability. If you don't, destroy this Aura.
// Whenever enchanted creature attacks or blocks, you may pay {1}. If you do, tap the creature, remove it from combat, and creatures it was blocking that had become blocked by only that creature this combat become unblocked. If you don't, destroy this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(IMPRISON, "Imprison", "{B}", ObjectFilter::creature())
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::Any)
                    .object(ObjectFilter::attached())
                    .with(EventPredicate::TapInCost(true)),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::counter(Objects::TriggeringOther))),
                otherwise: Some(Box::new(Effect::Destroy(Objects::This))),
            },
        )
        .with_text("Whenever a player activates an ability of enchanted creature with {T} in its activation cost that isn't a mana ability, you may pay {1}. If you do, counter that ability. If you don't, destroy this Aura."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(ObjectFilter::attached()),
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::Tap(Objects::Triggering),
                    // Rules 506.4 / 509.1h.
                    Effect::RemoveFromCombatAndUnblock(Objects::Triggering),
                ]))),
                otherwise: Some(Box::new(Effect::Destroy(Objects::This))),
            },
        )
        .with_text("Whenever enchanted creature attacks or blocks, you may pay {1}. If you do, tap the creature, remove it from combat, and creatures it was blocking that had become blocked by only that creature this combat become unblocked. If you don't, destroy this Aura."),
    )
}
