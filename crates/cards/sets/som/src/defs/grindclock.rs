use crate::helpers::*;
use crate::ids::GRINDCLOCK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Grindclock: {T}: Put a charge counter on this artifact.
// {T}: Target player mills X cards, where X is the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRINDCLOCK, "Grindclock", "{2}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                },
            )
            .with_text("{T}: Target player mills X cards, where X is the number of charge counters on this artifact."),
        )
}
