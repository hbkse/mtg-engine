use crate::ids::REIGN_OF_CHAOS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reign of Chaos: Choose one —
// • Destroy target Plains and target white creature.
// • Destroy target Island and target blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REIGN_OF_CHAOS, "Reign of Chaos", "{2}{R}{R}").modal(vec![
        (
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Plains"),
                ),
                // Rule 115.3: a second "target", which may be the same permanent.
                TargetSpec::object(ObjectFilter::creature().color(Color::White)).separate_word(),
            ],
            Effect::Destroy(Objects::EachTarget),
        ),
        (
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Island"),
                ),
                // Rule 115.3: a second "target", which may be the same permanent.
                TargetSpec::object(ObjectFilter::creature().color(Color::Blue)).separate_word(),
            ],
            Effect::Destroy(Objects::EachTarget),
        ),
    ])
}
