use crate::helpers::*;
use crate::ids::HUATLIS_SPURRING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Huatli's Spurring: Target creature gets +2/+0 until end of turn. If you control a Huatli planeswalker, that creature gets +4/+0 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUATLIS_SPURRING, "Huatli's Spurring", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            you_control_one(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Huatli")
                    .you_control(),
            ),
            Effect::pump(0, 4, 0),
            Effect::pump(0, 2, 0),
        ),
    )
}
