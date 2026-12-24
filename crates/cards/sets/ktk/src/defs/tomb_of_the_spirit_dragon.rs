use crate::helpers::*;
use crate::ids::TOMB_OF_THE_SPIRIT_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::ManaType;

// Tomb of the Spirit Dragon: {T}: Add {C}.
// {2}, {T}: You gain 1 life for each colorless creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(TOMB_OF_THE_SPIRIT_DRAGON, "Tomb of the Spirit Dragon")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(creatures_you_control().colorless()),
                },
            )
            .with_text("{2}, {T}: You gain 1 life for each colorless creature you control."),
        )
}
