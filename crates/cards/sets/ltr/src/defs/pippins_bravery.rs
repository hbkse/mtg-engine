use crate::ids::PIPPINS_BRAVERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pippin's Bravery: You may sacrifice a Food. If you do, target creature gets +4/+4 until end of turn. Otherwise, that creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PIPPINS_BRAVERY, "Pippin's Bravery", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().subtype("Food").you_control(),
            },
            then: Some(Box::new(Effect::pump(0, 4, 4))),
            otherwise: Some(Box::new(Effect::pump(0, 2, 2))),
        },
    )
}
