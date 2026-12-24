use crate::helpers::*;
use crate::ids::OHABI_CALERIA;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ohabi Caleria: Reach
// Untap all Archers you control during each other player's untap step.
// Whenever an Archer you control deals damage to a creature, you may pay {2}. If you do, draw a card.
pub fn card() -> CardDefinition {
    let archers = || ObjectFilter::permanent().subtype("Archer").you_control();
    CardDefinition::creature(OHABI_CALERIA, "Ohabi Caleria", "{1}{G}{W}", &["Elf", "Archer"], 1, 3)
        .legendary()
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::Static(
            StaticAbility::UntapDuringOtherPlayersUntapSteps { filter: archers() },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(archers(), None, DamageRecipient::Creature),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever an Archer you control deals damage to a creature, you may pay {2}. If you do, draw a card."),
        )
}
