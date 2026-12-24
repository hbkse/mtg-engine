use crate::helpers::*;
use crate::ids::TEFERIS_REPROACH;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Teferi's Reproach: Choose target opponent. Until that player's next turn, they gain protection from everything and their life total can't change. All nonland permanents they control phase out. (While they're phased out, they're treated as though they don't exist. They phase in before that player untaps during their next untap step.)
// Exile Teferi's Reproach.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEFERIS_REPROACH, "Teferi's Reproach", "{2}{W}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::UntilNextTurnOf {
                player: PlayerRef::Target(0),
                effect: Box::new(Effect::grant_player_abilities_to(
                    PlayerRef::Target(0),
                    vec![
                        // Rule 702.16j: protection from everything.
                        Ability::Static(StaticAbility::you_have(Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any),
                        ))),
                        // Rules 119.7-119.8.
                        Ability::Static(StaticAbility::life_total_cant_change(Who::You)),
                    ],
                )),
            },
            Effect::phase_out(Objects::Matching(
                nonland_permanent().controlled_by_target(0),
            )),
            Effect::exile(Objects::This),
        ]),
    )
}
