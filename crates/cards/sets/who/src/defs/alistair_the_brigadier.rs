use crate::helpers::*;
use crate::ids::ALISTAIR_THE_BRIGADIER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Alistair, the Brigadier: Whenever you cast a historic spell, create a 1/1 white Soldier creature token. (Artifacts, legendaries, and Sagas are historic.)
// Whenever Alistair attacks, you may pay {8}. If you do, creatures you control get +X/+X until end of turn, where X is the number of historic permanents you control.
pub fn card() -> CardDefinition {
    let historic = || count(ObjectFilter::permanent().historic().you_control());
    CardDefinition::creature(
        ALISTAIR_THE_BRIGADIER,
        "Alistair, the Brigadier",
        "{1}{G}{W}{U}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![],
            Effect::create_tokens(token("who", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever you cast a historic spell, create a 1/1 white Soldier creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{8}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: historic(),
                    toughness: historic(),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Alistair attacks, you may pay {8}. If you do, creatures you control get +X/+X until end of turn, where X is the number of historic permanents you control."),
    )
}
