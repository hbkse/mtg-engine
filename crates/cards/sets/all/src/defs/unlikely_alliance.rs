use crate::helpers::*;
use crate::ids::UNLIKELY_ALLIANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unlikely Alliance: {1}{W}: Target nonattacking, nonblocking creature gets +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNLIKELY_ALLIANCE, "Unlikely Alliance", "{1}{W}").with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .except(ObjectFilter::creature().attacking())
                    .except(ObjectFilter::creature().is_blocking()),
            )],
            Effect::pump(Objects::Target(0), 0, 2),
        )
        .with_text(
            "{1}{W}: Target nonattacking, nonblocking creature gets +0/+2 until end of turn.",
        ),
    )
}
