use crate::helpers::*;
use crate::ids::ARCHWAY_OF_INNOVATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::ObjectFilter;

// Archway of Innovation: This land enters tapped unless you control an Island.
// {T}: Add {U}.
// {U}, {T}: The next spell you cast this turn has improvise. (Your artifacts can help cast that spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ARCHWAY_OF_INNOVATION, "Archway of Innovation")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Island"),
        )))
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(
            // Rule 611.2f.
            Ability::activated(
                vec![mana("{U}"), Cost::Tap],
                vec![],
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell(),
                    ability: Box::new(Ability::improvise()),
                },
            )
            .with_text("{U}, {T}: The next spell you cast this turn has improvise."),
        )
}
