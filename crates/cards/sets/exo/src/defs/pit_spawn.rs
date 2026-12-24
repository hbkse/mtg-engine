use crate::helpers::*;
use crate::ids::PIT_SPAWN;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Pit Spawn: First strike
// At the beginning of your upkeep, sacrifice this creature unless you pay {B}{B}.
// Whenever this creature deals damage to a creature, exile that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PIT_SPAWN, "Pit Spawn", "{4}{B}{B}{B}", &["Demon"], 6, 4)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}{B}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this creature unless you pay {B}{B}.",
            ),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::exile(Objects::Triggering),
            )
            .with_text("Whenever this creature deals damage to a creature, exile that creature."),
        )
}
