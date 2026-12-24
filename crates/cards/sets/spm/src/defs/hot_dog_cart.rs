use crate::helpers::*;
use crate::ids::HOT_DOG_CART;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hot Dog Cart: When this artifact enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HOT_DOG_CART, "Hot Dog Cart", "{3}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("spm", token_ids::FOOD), 1))
                .with_text("When this artifact enters, create a Food token."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
