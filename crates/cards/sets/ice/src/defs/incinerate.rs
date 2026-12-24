use crate::ids::INCINERATE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Incinerate: Incinerate deals 3 damage to any target. A creature dealt damage this way can't be regenerated this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INCINERATE, "Incinerate", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0).named("damaged"),
            // Rule 120.3: the creature the damage instruction dealt damage to.
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature().among(Objects::named("damaged"))),
                Restriction::CantBeRegenerated,
            ),
        ]),
    )
}
