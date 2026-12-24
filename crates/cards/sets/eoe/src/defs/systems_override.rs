use crate::helpers::*;
use crate::ids::SYSTEMS_OVERRIDE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Systems Override: Gain control of target artifact or creature until end of turn. Untap that permanent. It gains haste until end of turn. If it's a Spacecraft, put ten charge counters on it. If you do, remove ten charge counters from it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SYSTEMS_OVERRIDE, "Systems Override", "{2}{R}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Spacecraft"),
                },
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: charge(),
                        count: Amount::Fixed(10),
                    },
                    // The delayed ability keeps the target (rule 603.7c).
                    at_next_end_step(Effect::RemoveCounters {
                        from: Objects::Target(0),
                        counter: charge(),
                        count: Amount::Fixed(10),
                    }),
                ]),
            ),
        ]),
    )
}
