use crate::helpers::*;
use crate::ids::ORAZCA_RELIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::ManaType;

// Orazca Relic: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// {T}: Add {C}.
// {T}, Sacrifice this artifact: You gain 3 life and draw a card. Activate only if you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORAZCA_RELIC, "Orazca Relic", "{3}")
        .with_ability(Ability::ascend())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
                false,
                false,
                Some(Condition::citys_blessing()),
            )
            .with_text("{T}, Sacrifice this artifact: You gain 3 life and draw a card. Activate only if you have the city's blessing."),
        )
}
