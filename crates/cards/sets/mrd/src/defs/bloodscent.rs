use crate::ids::BLOODSCENT;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Bloodscent: All creatures able to block target creature this turn do so.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOODSCENT, "Bloodscent", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::restrict(Objects::Target(0), Restriction::AllAbleToBlockDoSo),
    )
}
