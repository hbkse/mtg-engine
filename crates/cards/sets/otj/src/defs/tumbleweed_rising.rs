use crate::helpers::*;
use crate::ids::TUMBLEWEED_RISING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Tumbleweed Rising: Create an X/X green Elemental creature token, where X is the greatest power among creatures you control.
// Plot {2}{G} (You may pay {2}{G} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TUMBLEWEED_RISING, "Tumbleweed Rising", "{1}{G}")
        .spell(
            vec![],
            Effect::sized_tokens(
                token("otj", token_ids::ELEMENTAL_X_X_GREEN),
                Amount::Fixed(1),
                Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestPower,
                },
            ),
        )
        .with_ability(Ability::plot("{2}{G}"))
}
