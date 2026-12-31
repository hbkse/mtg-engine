use crate::helpers::*;
use crate::ids::CLOCKWORK_SWARM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Clockwork Swarm: This creature enters with four +1/+0 counters on it.
// This creature can't be blocked by Walls.
// At end of combat, if this creature attacked or blocked this combat, remove a +1/+0 counter from it.
// {X}, {T}: Put up to X +1/+0 counters on this creature. This ability can't cause the total number of +1/+0 counters on this creature to be greater than four. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    clockwork(
        CardDefinition::creature(CLOCKWORK_SWARM, "Clockwork Swarm", "{4}", &["Insect"], 0, 3)
            .also_type(CardType::Artifact)
            .with_ability(Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeBlockedBy(
                    ObjectFilter::permanent().subtype("Wall"),
                ),
            })),
        4,
        "four",
    )
}
