use crate::helpers::*;
use crate::ids::SIGIL_OF_THE_NEW_DAWN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sigil of the New Dawn: Whenever a creature is put into your graveyard from the battlefield, you may pay {1}{W}. If you do, return that card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SIGIL_OF_THE_NEW_DAWN, "Sigil of the New Dawn", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().you_own()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{W}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::Triggering))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a creature is put into your graveyard from the battlefield, you may pay {1}{W}. If you do, return that card to your hand."),
        )
}
