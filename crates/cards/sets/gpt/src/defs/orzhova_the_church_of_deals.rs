use crate::helpers::*;
use crate::ids::ORZHOVA_THE_CHURCH_OF_DEALS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Orzhova, the Church of Deals: {T}: Add {C}.
// {3}{W}{B}, {T}: Target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::land(ORZHOVA_THE_CHURCH_OF_DEALS, "Orzhova, the Church of Deals")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}{B}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
            )
            .with_text("{3}{W}{B}, {T}: Target player loses 1 life and you gain 1 life."),
        )
}
