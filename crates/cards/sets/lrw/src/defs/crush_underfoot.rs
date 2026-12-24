use crate::helpers::*;
use crate::ids::CRUSH_UNDERFOOT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Crush Underfoot: Choose a Giant creature you control. It deals damage equal to its power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUSH_UNDERFOOT, "Crush Underfoot", "{1}{R}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Giant"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                // Chosen as it resolves; with no Giant, nothing happens.
                Effect::choose_objects(
                    PlayerRef::Controller,
                    creatures_you_control().subtype("Giant"),
                    1,
                )
                .named("chosen"),
                Effect::DealDamage {
                    from: Objects::named("chosen"),
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("chosen"),
                        what: Quantity::Power,
                    },
                },
            ]),
        )
}
