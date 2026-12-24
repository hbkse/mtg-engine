use crate::helpers::*;
use crate::ids::SOUL_CHARMER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost, That};
use mtg_engine_core::target::ObjectFilter;

// Soul Charmer: Whenever this creature deals combat damage to a creature, you gain 2 life unless that creature's controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOUL_CHARMER, "Soul Charmer", "{2}{W}", &["Human", "Rebel"], 2, 2).with_ability(
        // Rule 118.12.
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
                otherwise: Some(Box::new(Effect::gain_life(2))),
            },
        )
        .with_text("Whenever this creature deals combat damage to a creature, you gain 2 life unless that creature's controller pays {2}."),
    )
}
