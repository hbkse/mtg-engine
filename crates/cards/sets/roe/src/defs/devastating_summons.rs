use crate::helpers::*;
use crate::ids::DEVASTATING_SUMMONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Devastating Summons: As an additional cost to cast this spell, sacrifice X lands.
// Create two X/X red Elemental creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVASTATING_SUMMONS, "Devastating Summons", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeX(
            ObjectFilter::permanent().with_type(CardType::Land),
        )))
        .spell(
            vec![],
            Effect::sized_tokens(
                token("roe", crate::token_ids::ELEMENTAL_X_X_RED),
                Amount::Fixed(2),
                Amount::X,
            ),
        )
}
