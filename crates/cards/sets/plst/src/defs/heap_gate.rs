use crate::helpers::*;
use crate::ids::HEAP_GATE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Heap Gate: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// {1}, {T}, Tap an untapped Gate you control: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::land(HEAP_GATE, "Heap Gate")
        .with_subtypes(&["Gate"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::tap_matching(ObjectFilter::permanent().subtype("Gate").you_control(), 1),
                ],
                vec![],
                Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
            )
            .with_text("{1}, {T}, Tap an untapped Gate you control: Create a Treasure token."),
        )
}
