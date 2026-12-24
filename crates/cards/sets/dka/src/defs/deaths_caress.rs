use crate::ids::DEATHS_CARESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Death's Caress: Destroy target creature. If that creature was a Human, you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATHS_CARESS, "Death's Caress", "{3}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Human"),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                },
            ),
        ]),
    )
}
