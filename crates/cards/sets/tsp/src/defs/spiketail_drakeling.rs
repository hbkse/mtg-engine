use crate::helpers::*;
use crate::ids::SPIKETAIL_DRAKELING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spiketail Drakeling: Flying
// Sacrifice this creature: Counter target spell unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKETAIL_DRAKELING,
        "Spiketail Drakeling",
        "{1}{U}{U}",
        &["Drake"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("Sacrifice this creature: Counter target spell unless its controller pays {2}."),
    )
}
