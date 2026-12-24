use crate::helpers::*;
use crate::ids::MEMORIAL_TO_FOLLY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::TargetSpec;

// Memorial to Folly: This land enters tapped.
// {T}: Add {B}.
// {2}{B}, {T}, Sacrifice this land: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(MEMORIAL_TO_FOLLY, "Memorial to Folly")
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::add_mana(Black)))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{2}{B}, {T}, Sacrifice this land: Return target creature card from your graveyard to your hand."),
        )
}
