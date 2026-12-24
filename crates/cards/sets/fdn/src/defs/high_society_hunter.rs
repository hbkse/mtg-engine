use crate::helpers::*;
use crate::ids::HIGH_SOCIETY_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// High-Society Hunter: Flying. Whenever this creature attacks, you may sacrifice another creature. If you do, put a +1/+1 counter on this creature. Whenever another nontoken creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGH_SOCIETY_HUNTER,
        "High-Society Hunter",
        "{3}{B}{B}",
        &["Vampire", "Noble"],
        5,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::when_attacks(Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Sacrifice {
            filter: creatures_you_control().other(),
        },
        then: Some(Box::new(Effect::plus_one_counters_on_self(1))),
        otherwise: None,
    }).with_text("Whenever this creature attacks, you may sacrifice another creature. If you do, put a +1/+1 counter on this creature."))
    .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::creature().other().token(false)),
        vec![],
        Effect::draw(1),
    ).with_text("Whenever another nontoken creature dies, draw a card."))
}
