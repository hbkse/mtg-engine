use crate::helpers::*;
use crate::ids::DEATH_CHARMER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost, That};
use mtg_engine_core::target::ObjectFilter;

// Death Charmer: Whenever this creature deals combat damage to a creature, that creature's controller loses 2 life unless they pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEATH_CHARMER, "Death Charmer", "{2}{B}", &["Worm", "Mercenary"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::PayOrElse {
                payer: PlayerRef::ControllerOf(That::Triggering),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(lose(2, PlayerRef::ControllerOf(That::Triggering)))),
            },
            )
            .with_text("Whenever this creature deals combat damage to a creature, that creature's controller loses 2 life unless they pay {2}."),
        )
}
