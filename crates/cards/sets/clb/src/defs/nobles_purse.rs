use crate::helpers::*;
use crate::ids::NOBLES_PURSE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Noble's Purse: This artifact enters tapped and with three coin counters on it.
// {T}, Remove a coin counter from this artifact: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NOBLES_PURSE, "Noble's Purse", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("coin"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("coin"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
            )
            .with_text("{T}, Remove a coin counter from this artifact: Create a Treasure token."),
        )
}
