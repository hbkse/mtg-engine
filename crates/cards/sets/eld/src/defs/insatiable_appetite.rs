use crate::ids::INSATIABLE_APPETITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Insatiable Appetite: You may sacrifice a Food. If you do, target creature gets +5/+5 until end of turn. Otherwise, that creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSATIABLE_APPETITE, "Insatiable Appetite", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().subtype("Food").you_control(),
            },
            then: Some(Box::new(Effect::pump(0, 5, 5))),
            otherwise: Some(Box::new(Effect::pump(0, 3, 3))),
        },
    )
}
