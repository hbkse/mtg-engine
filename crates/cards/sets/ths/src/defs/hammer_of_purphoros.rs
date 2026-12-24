use crate::helpers::*;
use crate::ids::HAMMER_OF_PURPHOROS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hammer of Purphoros: Creatures you control have haste.
// {2}{R}, {T}, Sacrifice a land: Create a 3/3 colorless Golem enchantment artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HAMMER_OF_PURPHOROS, "Hammer of Purphoros", "{1}{R}{R}")
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{R}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                ],
                vec![],
                Effect::create_tokens(
                    token("ths", token_ids::GOLEM_3_3_COLORLESS_ENCHANTMENT_ARTIFACT),
                    1,
                ),
            )
            .with_text("{2}{R}, {T}, Sacrifice a land: Create a 3/3 colorless Golem enchantment artifact creature token."),
        )
}
