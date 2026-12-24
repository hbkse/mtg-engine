use crate::helpers::*;
use crate::ids::METALLURGIC_SUMMONINGS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Metallurgic Summonings: Whenever you cast an instant or sorcery spell, create an X/X colorless Construct artifact creature token, where X is that spell's mana value.
// {3}{U}{U}, Exile this enchantment: Return all instant and sorcery cards from your graveyard to your hand. Activate only if you control six or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(METALLURGIC_SUMMONINGS, "Metallurgic Summonings", "{3}{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(instant_or_sorcery_spell()),
                vec![],
                Effect::sized_tokens(
                    token("kld", token_ids::CONSTRUCT_X_X_COLORLESS),
                    Amount::Fixed(1),
                    Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    },
                ),
            )
            .with_text("Whenever you cast an instant or sorcery spell, create an X/X colorless Construct artifact creature token, where X is that spell's mana value."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(control_at_least(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    6,
                )),
                ..ActivatedAbility::new(
                    vec![mana("{3}{U}{U}"), Cost::ExileThis],
                    vec![],
                    Effect::ReturnToHand(Objects::Matching(instant_or_sorcery_in_your_graveyard())),
                )
            })
            .with_text("{3}{U}{U}, Exile this enchantment: Return all instant and sorcery cards from your graveyard to your hand. Activate only if you control six or more artifacts."),
        )
}
