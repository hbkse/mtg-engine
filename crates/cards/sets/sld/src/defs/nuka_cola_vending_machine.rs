use crate::helpers::*;
use crate::ids::NUKA_COLA_VENDING_MACHINE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Nuka-Cola Vending Machine: {1}, {T}: Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever you sacrifice a Food, create a tapped Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NUKA_COLA_VENDING_MACHINE, "Nuka-Cola Vending Machine", "{3}")
.with_ability(
    Ability::activated(
        vec![mana("{1}"), Cost::Tap],
        vec![],
        Effect::create_tokens(token("pip", token_ids::FOOD), 1),
    )
    .with_text("{1}, {T}: Create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
)
.with_ability(
    Ability::triggered(
        Trigger::sacrificed(ObjectFilter::permanent().you_control().subtype("Food")),
        vec![],
        Effect::create_tokens(token("pip", token_ids::TREASURE), 1).tokens_tapped(),
    )
    .with_text("Whenever you sacrifice a Food, create a tapped Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
)
}
