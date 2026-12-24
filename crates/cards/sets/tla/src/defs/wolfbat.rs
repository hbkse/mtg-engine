use crate::helpers::*;
use crate::ids::WOLFBAT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Wolfbat: Flying
// Whenever you draw your second card each turn, you may pay {B}. If you do, return this card from your graveyard to the battlefield with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOLFBAT, "Wolfbat", "{2}{B}", &["Wolf", "Bat"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            // Rule 113.6: it works only while the card is in the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::draws(Who::You, Some(2)),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(return_with_finality_counter())),
                    otherwise: None,
                },
            )
            .with_text("Whenever you draw your second card each turn, you may pay {B}. If you do, return this card from your graveyard to the battlefield with a finality counter on it."),
        )
}
