use crate::helpers::*;
use crate::ids::THE_LONELY_MOUNTAIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// The Lonely Mountain: ({T}: Add {R}.)
// This land enters tapped unless you control an Equipment.
// {4}{R}, {T}: Create a 2/2 red Dwarf creature token. This ability costs {1} less to activate for each Equipment you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let equipment = ObjectFilter::permanent().subtype("Equipment").you_control();
    CardDefinition::land(THE_LONELY_MOUNTAIN, "The Lonely Mountain")
        .with_subtypes(&["Mountain"])
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(enters_tapped_unless(you_control_one(equipment.clone())))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                costs_less: Some(count(equipment)),
                ..ActivatedAbility::new(
                    vec![mana("{4}{R}"), Cost::Tap],
                    vec![],
                    Effect::create_tokens(token("hob", token_ids::DWARF_2_2_RED), 1),
                )
            })
            .with_text("{4}{R}, {T}: Create a 2/2 red Dwarf creature token. This ability costs {1} less to activate for each Equipment you control. Activate only as a sorcery."),
        )
}
