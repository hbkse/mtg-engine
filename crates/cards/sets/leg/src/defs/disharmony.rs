use crate::ids::DISHARMONY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disharmony: Cast this spell only during combat before blockers are declared.
// Untap target attacking creature and remove it from combat. Gain control of that creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISHARMONY, "Disharmony", "{2}{R}")
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: true,
        }))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::RemoveFromCombat(Objects::Target(0)),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
            ]),
        )
}
