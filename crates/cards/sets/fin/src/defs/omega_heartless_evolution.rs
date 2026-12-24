use crate::helpers::*;
use crate::ids::OMEGA_HEARTLESS_EVOLUTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Omega, Heartless Evolution: Wave Cannon — When Omega enters, for each opponent, tap up to one target nonland permanent that opponent controls. Put X stun counters on each of those permanents and you gain X life, where X is the number of nonbasic lands you control. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    let x = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic)
                .you_control(),
        )
    };
    CardDefinition::creature(
        OMEGA_HEARTLESS_EVOLUTION,
        "Omega, Heartless Evolution",
        "{5}{G}{U}",
        &["Robot"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Two players: one opponent, so one optional target.
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).optional()],
            Effect::seq(vec![
                tap_and_stun_counters(Objects::EachTarget, x()),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
            ]),
        )
        .with_text("Wave Cannon — When Omega enters, for each opponent, tap up to one target nonland permanent that opponent controls. Put X stun counters on each of those permanents and you gain X life, where X is the number of nonbasic lands you control. (If a permanent with a stun counter would become untapped, remove one from it instead.)"),
    )
}
