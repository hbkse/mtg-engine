use crate::helpers::*;
use crate::ids::MAUSOLEUM_WANDERER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mausoleum Wanderer: Flying
// Whenever another Spirit you control enters, this creature gets +1/+1 until end of turn.
// Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {X}, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAUSOLEUM_WANDERER,
        "Mausoleum Wanderer",
        "{U}",
        &["Spirit"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Spirit").you_control().other()),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever another Spirit you control enters, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            // Rules 118.12 / 608.2h: X is its power as it last existed.
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {X}, where X is this creature's power."),
    )
}
