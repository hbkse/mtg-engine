use crate::helpers::*;
use crate::ids::KURO_PITLORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::TargetSpec;

// Kuro, Pitlord: At the beginning of your upkeep, sacrifice Kuro unless you pay {B}{B}{B}{B}.
// Pay 1 life: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KURO_PITLORD,
        "Kuro, Pitlord",
        "{6}{B}{B}{B}",
        &["Demon", "Spirit"],
        9,
        9,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}{B}{B}{B}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice Kuro unless you pay {B}{B}{B}{B}."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(1)],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("Pay 1 life: Target creature gets -1/-1 until end of turn."),
    )
}
