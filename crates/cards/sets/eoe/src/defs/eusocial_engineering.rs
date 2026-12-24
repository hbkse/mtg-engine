use crate::helpers::*;
use crate::ids::EUSOCIAL_ENGINEERING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eusocial Engineering: Landfall — Whenever a land you control enters, create a 2/2 colorless Robot artifact creature token.
// Warp {1}{G} (You may cast this card from your hand for its warp cost. Exile this enchantment at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EUSOCIAL_ENGINEERING, "Eusocial Engineering", "{3}{G}{G}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::create_tokens(token("eoe", token_ids::ROBOT_2_2_COLORLESS), 1),
            )
            .with_text(
                "Landfall — Whenever a land you control enters, create a 2/2 colorless Robot artifact creature token.",
            ),
        )
        .with_ability(Ability::warp("{1}{G}"))
}
