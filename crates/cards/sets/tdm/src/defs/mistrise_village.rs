use crate::helpers::*;
use crate::ids::MISTRISE_VILLAGE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::ObjectFilter;

// Mistrise Village: This land enters tapped unless you control a Mountain or a Forest.
// {T}: Add {U}.
// {U}, {T}: The next spell you cast this turn can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::land(MISTRISE_VILLAGE, "Mistrise Village")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Mountain")
                .subtype("Forest"),
        )))
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(
            // Rule 611.2f.
            Ability::activated(
                vec![mana("{U}"), Cost::Tap],
                vec![],
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell(),
                    ability: Box::new(Ability::Static(StaticAbility::cant_be_countered(
                        ObjectFilter::spell().this(),
                    ))),
                },
            )
            .with_text("{U}, {T}: The next spell you cast this turn can't be countered."),
        )
}
