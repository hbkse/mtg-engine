use crate::ids::BOOM_BUST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boom // Bust
// Boom ({1}{R}, Sorcery): Destroy target land you control and target land you don't control.
// Bust ({5}{R}, Sorcery): Destroy all lands.
pub fn card() -> CardDefinition {
    let id = BOOM_BUST;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Boom", "{1}{R}").spell(
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .opponent_controls(),
                ),
            ],
            Effect::Destroy(Objects::EachTarget),
        ),
        CardDefinition::sorcery(id, "Bust", "{5}{R}").spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Land),
            )),
        ),
    )
}
