use crate::helpers::*;
use crate::ids::PAWN_OF_ULAMOG;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pawn of Ulamog: Whenever this creature or another nontoken creature you control dies, you may create a 0/1 colorless Eldrazi Spawn creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(PAWN_OF_ULAMOG, "Pawn of Ulamog", "{1}{B}{B}", &["Vampire", "Shaman"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature().you_control().token(false).other(),
            ])),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(token("roe", token_ids::ELDRAZI_SPAWN), 1)),
            },
        )
        .with_text("Whenever this creature or another nontoken creature you control dies, you may create a 0/1 colorless Eldrazi Spawn creature token. It has \"Sacrifice this token: Add {C}.\""),
    )
}
