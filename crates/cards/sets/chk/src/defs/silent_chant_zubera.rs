use crate::helpers::*;
use crate::ids::SILENT_CHANT_ZUBERA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Silent-Chant Zubera: When this creature dies, you gain 2 life for each Zubera that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_CHANT_ZUBERA,
        "Silent-Chant Zubera",
        "{1}{W}",
        &["Zubera", "Spirit"],
        1,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(Box::new(zubera_died()), 2),
        })
        .with_text("When this creature dies, you gain 2 life for each Zubera that died this turn."),
    )
}
