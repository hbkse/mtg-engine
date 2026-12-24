use crate::helpers::*;
use crate::ids::VEINWITCH_COVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Veinwitch Coven: Menace
// Whenever you gain life, you may pay {B}. If you do, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEINWITCH_COVEN, "Veinwitch Coven", "{2}{B}", &["Vampire", "Warlock"], 3, 3)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you gain life, you may pay {B}. If you do, return target creature card from your graveyard to your hand."),
        )
}
