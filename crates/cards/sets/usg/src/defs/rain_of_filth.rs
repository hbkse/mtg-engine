use crate::helpers::*;
use crate::ids::RAIN_OF_FILTH;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Rain of Filth: Until end of turn, lands you control gain "Sacrifice this land: Add {B}."
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAIN_OF_FILTH, "Rain of Filth", "{B}")
        // Rule 611.2c: only the lands you control as this resolves.
        .spell(
            vec![],
            Effect::gain_ability(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                mana_ability(vec![Cost::SacrificeThis], Effect::add_mana(ManaType::Black))
                    .with_text("Sacrifice this land: Add {B}."),
            ),
        )
}
