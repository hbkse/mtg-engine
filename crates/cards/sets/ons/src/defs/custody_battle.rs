use crate::helpers::*;
use crate::ids::CUSTODY_BATTLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Custody Battle: Enchant creature
// Enchanted creature has "At the beginning of your upkeep, target opponent gains control of this creature unless you sacrifice a land."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CUSTODY_BATTLE,
        "Custody Battle",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                },
                then: None,
                otherwise: Some(Box::new(Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                })),
            },
        )
        .with_text("At the beginning of your upkeep, target opponent gains control of this creature unless you sacrifice a land."),
    ))
}
