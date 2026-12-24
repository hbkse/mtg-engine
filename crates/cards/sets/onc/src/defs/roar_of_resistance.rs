use crate::helpers::*;
use crate::ids::ROAR_OF_RESISTANCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Roar of Resistance: Creature tokens you control have haste.
// Whenever one or more creatures attack, you may pay {1}{R}. If you do, creatures attacking your opponents and/or planeswalkers they control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROAR_OF_RESISTANCE, "Roar of Resistance", "{1}{R}")
.with_ability(Ability::grant(creatures_you_control().token(true), Keyword::Haste))
.with_ability(Ability::triggered(
    Trigger::OneOrMore(EventFilter::new(EventKind::Attacked).object(ObjectFilter::creature())),
    vec![],
    Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Mana { mana: cost("{1}{R}"), life: 0 },
        then: Some(Box::new(Effect::pump(
            Objects::Matching(ObjectFilter::creature().with(Predicate::AttackingPlayer {
                player: ControllerFilter::Opponent,
                or_planeswalker: true,
            })),
            2,
            0,
        ))),
        otherwise: None,
    },
).with_text("Whenever one or more creatures attack, you may pay {1}{R}. If you do, creatures attacking your opponents and/or planeswalkers they control get +2/+0 until end of turn."))
}
