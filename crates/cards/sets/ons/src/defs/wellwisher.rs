use crate::helpers::*;
use crate::ids::WELLWISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wellwisher: {T}: You gain 1 life for each Elf on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WELLWISHER, "Wellwisher", "{1}{G}", &["Elf"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: number_of("Elf"),
            },
        )
        .with_text("{T}: You gain 1 life for each Elf on the battlefield."),
    )
}
