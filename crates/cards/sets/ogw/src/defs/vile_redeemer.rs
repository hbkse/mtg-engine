use crate::helpers::*;
use crate::ids::VILE_REDEEMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;

// Vile Redeemer: Devoid (This card has no color.)
// Flash
// When you cast this spell, you may pay {C}. If you do, create a 1/1 colorless Eldrazi Scion creature token for each nontoken creature that died under your control this turn. Those tokens have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(VILE_REDEEMER, "Vile Redeemer", "{2}{G}", &["Eldrazi"], 3, 3)
        .devoid()
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{C}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("ogw", token_ids::ELDRAZI_SCION),
                        Amount::count_this_turn(EventFilter::dies(
                            creatures_you_control().token(false),
                        )),
                    ))),
                    otherwise: None,
                },
            )
            .with_text("When you cast this spell, you may pay {C}. If you do, create a 1/1 colorless Eldrazi Scion creature token for each nontoken creature that died under your control this turn. Those tokens have \"Sacrifice this token: Add {C}.\""),
        )
}
