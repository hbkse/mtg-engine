use crate::helpers::*;
use crate::ids::VOLDAREN_ESTATE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Voldaren Estate: {T}: Add {C}.
// {T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast a Vampire spell.
// {5}, {T}: Create a Blood token. This ability costs {1} less to activate for each Vampire you control. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::land(VOLDAREN_ESTATE, "Voldaren Estate")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: ANY_COLOR.to_vec(),
                    count: 1,
                },
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().subtype("Vampire")),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
            )
            .with_text("{5}, {T}: Create a Blood token. This ability costs {1} less to activate for each Vampire you control."),
        )
        .with_ability(Ability::Static(StaticAbility::activation_cost_reduction(
            ObjectFilter::attached_self(),
            count(ObjectFilter::permanent().subtype("Vampire").you_control()),
        )))
}
