use crate::helpers::battalion;
use crate::ids::SONTARAN_GENERAL;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sontaran General: Trample, haste
// Battalion — Whenever this creature and at least two other creatures attack, for each opponent, goad up to one target creature that player controls. Those creatures can't block this turn. (Until your next turn, they attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SONTARAN_GENERAL, "Sontaran General", "{4}{R}", &["Alien", "Soldier"], 5, 5)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                battalion(),
                vec![TargetSpec::creature().opponent_controls().one_per_controller()],
                Effect::seq(vec![
                    Effect::goad(Objects::EachTarget),
                    Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
                ]),
            )
            .with_text("Battalion — Whenever this creature and at least two other creatures attack, for each opponent, goad up to one target creature that player controls. Those creatures can't block this turn."),
        )
}
