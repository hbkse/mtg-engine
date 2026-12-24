use crate::helpers::*;
use crate::ids::ABUNDANT_COUNTRYSIDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Abundant Countryside: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a creature spell.
// {6}, {T}: Create a 1/1 colorless Shapeshifter creature token with changeling. (It's every creature type.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ABUNDANT_COUNTRYSIDE, "Abundant Countryside")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                },
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("ecc", token_ids::SHAPESHIFTER_1_1_COLORLESS), 1),
            )
            .with_text(
                "{6}, {T}: Create a 1/1 colorless Shapeshifter creature token with changeling.",
            ),
        )
}
