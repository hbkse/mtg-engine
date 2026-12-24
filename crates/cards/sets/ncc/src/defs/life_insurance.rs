use crate::helpers::*;
use crate::ids::LIFE_INSURANCE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Life Insurance: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// Whenever a nontoken creature dies, you lose 1 life and create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIFE_INSURANCE, "Life Insurance", "{3}{W}{B}")
        .with_ability(Ability::extort())
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().token(false)),
                vec![],
                Effect::seq(vec![
                    lose(1, PlayerRef::Controller),
                    Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
                ]),
            )
            .with_text(
                "Whenever a nontoken creature dies, you lose 1 life and create a Treasure token.",
            ),
        )
}
