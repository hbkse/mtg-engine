use crate::helpers::*;
use crate::ids::SLIP_ON_THE_RING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slip On the Ring: Exile target creature you own, then return it to the battlefield under your control. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLIP_ON_THE_RING, "Slip On the Ring", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().you_own())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::put_onto_battlefield(Objects::named("exiled")),
            Effect::ring_tempts_you(),
        ]),
    )
}
