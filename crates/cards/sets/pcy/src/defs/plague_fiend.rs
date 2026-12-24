use crate::helpers::cost;
use crate::ids::PLAGUE_FIEND;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost, That};
use mtg_engine_core::target::ObjectFilter;

// Plague Fiend: Whenever this creature deals combat damage to a creature, destroy that creature unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAGUE_FIEND, "Plague Fiend", "{1}{B}", &["Insect"], 1, 1).with_ability(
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
                otherwise: Some(Box::new(Effect::Destroy(Objects::Triggering))),
            },
        )
        .with_text("Whenever this creature deals combat damage to a creature, destroy that creature unless its controller pays {2}."),
    )
}
