use crate::helpers::*;
use crate::ids::MASK_OF_THE_JADECRAFTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Mask of the Jadecrafter: {X}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact creature token. Activate only as a sorcery.
// Unearth {2}{G} ({2}{G}: Return this card from your graveyard to the battlefield. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MASK_OF_THE_JADECRAFTER, "Mask of the Jadecrafter", "{2}")
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{X}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Rule 111.4: the token's size is set as it's created.
                Effect::sized_tokens(
                    token("bro", token_ids::GOLEM_X_X_COLORLESS_ARTIFACT),
                    Amount::Fixed(1),
                    Amount::X,
                ),
            )
            .with_text("{X}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact creature token. Activate only as a sorcery."),
        )
        .with_ability(Ability::unearth("{2}{G}"))
}
