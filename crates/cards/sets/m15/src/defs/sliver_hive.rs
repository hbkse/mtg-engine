use crate::helpers::*;
use crate::ids::SLIVER_HIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Colorless};
use mtg_engine_core::target::ObjectFilter;

// Sliver Hive: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Sliver spell.
// {5}, {T}: Create a 1/1 colorless Sliver creature token. Activate only if you control a Sliver.
pub fn card() -> CardDefinition {
    CardDefinition::land(SLIVER_HIVE, "Sliver Hive")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                },
                // Rule 106.6: a restriction on how the mana is spent.
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().subtype("Sliver")),
                    abilities_of: None,
                    other_costs: false,
                    equip_abilities: false,
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
        .with_ability(
            activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("m15", token_ids::SLIVER), 1),
                false,
                false,
                Some(you_control_one(ObjectFilter::permanent().subtype("Sliver"))),
            )
            .with_text("{5}, {T}: Create a 1/1 colorless Sliver creature token. Activate only if you control a Sliver."),
        )
}
