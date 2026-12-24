use crate::helpers::*;
use crate::ids::ARCH_OF_ORAZCA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::ManaType;

// Arch of Orazca: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// {T}: Add {C}.
// {5}, {T}: Draw a card. Activate only if you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARCH_OF_ORAZCA, "Arch of Orazca")
        .with_ability(Ability::ascend())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::draw(1),
                false,
                false,
                Some(Condition::citys_blessing()),
            )
            .with_text("{5}, {T}: Draw a card. Activate only if you have the city's blessing."),
        )
}
