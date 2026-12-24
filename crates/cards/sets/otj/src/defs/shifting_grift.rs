use crate::ids::SHIFTING_GRIFT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shifting Grift: Spree (Choose one or more additional costs.)
// + {2} — Exchange control of two target creatures.
// + {1} — Exchange control of two target artifacts.
// + {1} — Exchange control of two target enchantments.
pub fn card() -> CardDefinition {
    let exchange = |cost: &'static str, filter: ObjectFilter| {
        (
            cost,
            vec![
                TargetSpec::object(filter.clone()),
                TargetSpec::object(filter),
            ],
            Effect::ExchangeControl {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
    };
    CardDefinition::sorcery(SHIFTING_GRIFT, "Shifting Grift", "{U}{U}").spree(vec![
        exchange("{2}", ObjectFilter::creature()),
        exchange(
            "{1}",
            ObjectFilter::permanent().with_type(CardType::Artifact),
        ),
        exchange(
            "{1}",
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        ),
    ])
}
