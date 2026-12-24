use crate::helpers::*;
use crate::ids::MY_PRECIOUS_ALLURE_OF_POWER;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// My Precious: Equipped creature has hexproof and can't be blocked.
// Equip—{2}, Pay 2 life.
// // Allure of Power: As an additional cost to cast this spell, sacrifice a creature.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MY_PRECIOUS_ALLURE_OF_POWER, "My Precious", "{3}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::grant(ObjectFilter::attached(), Hexproof))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(Ability::equip_with(
            vec![mana("{2}"), Cost::PayLife(2)],
            "{2}, Pay 2 life",
            false,
        ))
        .with_adventure(
            CardDefinition::instant(MY_PRECIOUS_ALLURE_OF_POWER, "Allure of Power", "{1}{B}")
                .with_subtypes(&["Adventure"])
                .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
                    creatures_you_control(),
                )))
                .spell(vec![], Effect::draw(2)),
        )
}
