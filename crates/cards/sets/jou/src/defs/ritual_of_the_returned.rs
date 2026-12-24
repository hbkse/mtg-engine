use crate::helpers::*;
use crate::ids::RITUAL_OF_THE_RETURNED;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Ritual of the Returned: Exile target creature card from your graveyard. Create a black Zombie creature token. Its power is equal to that card's power and its toughness is equal to that card's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RITUAL_OF_THE_RETURNED, "Ritual of the Returned", "{3}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::sized_tokens_pt(
                token("jou", token_ids::ZOMBIE_X_X_BLACK),
                Amount::Fixed(1),
                Amount::Quantity {
                    of: Objects::named("exiled"),
                    what: Quantity::Power,
                },
                Amount::Quantity {
                    of: Objects::named("exiled"),
                    what: Quantity::Toughness,
                },
            ),
        ]),
    )
}
