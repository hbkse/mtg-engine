use crate::helpers::*;
use crate::ids::TRANSMOGRANT_ALTAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Transmogrant Altar: {B}, {T}, Sacrifice a creature: Add {C}{C}{C}.
// {2}, {T}, Sacrifice a creature: Create a 3/3 colorless Zombie artifact creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRANSMOGRANT_ALTAR, "Transmogrant Altar", "{3}")
        .with_ability(mana_ability(
            vec![
                mana("{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; 3])),
        ))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature()),
                ],
                vec![],
                Effect::create_tokens(token("bro", token_ids::ZOMBIE_3_3_COLORLESS), 1),
            )
            .with_text("{2}, {T}, Sacrifice a creature: Create a 3/3 colorless Zombie artifact creature token. Activate only as a sorcery."),
        )
}
