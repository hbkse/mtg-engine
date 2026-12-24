use crate::ids::MULTANIS_DECREE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Multani's Decree: Destroy all enchantments. You gain 2 life for each enchantment destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MULTANIS_DECREE, "Multani's Decree", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            ))
            .named("destroyed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(Amount::Aggregate {
                        over: Objects::named("destroyed"),
                        what: Aggregate::Count,
                    }),
                    2,
                ),
            },
        ]),
    )
}
