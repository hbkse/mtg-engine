use crate::ids::POLITICAL_TRICKERY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Political Trickery: Exchange control of target land you control and target land an opponent controls. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POLITICAL_TRICKERY, "Political Trickery", "{2}{U}").spell(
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
        Effect::ExchangeControl {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
