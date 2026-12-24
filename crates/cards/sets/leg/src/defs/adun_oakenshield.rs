use crate::helpers::*;
use crate::ids::ADUN_OAKENSHIELD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Adun Oakenshield: {B}{R}{G}, {T}: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADUN_OAKENSHIELD,
        "Adun Oakenshield",
        "{B}{R}{G}",
        &["Human", "Knight"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{B}{R}{G}"), Cost::Tap],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{B}{R}{G}, {T}: Return target creature card from your graveyard to your hand."),
    )
}
