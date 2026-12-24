use crate::ids::SEEDS_OF_INNOCENCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Seeds of Innocence: Destroy all artifacts. They can't be regenerated. The controller of each of those artifacts gains life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEEDS_OF_INNOCENCE, "Seeds of Innocence", "{1}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call(
                "those",
                Objects::Matching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ),
            Effect::destroy_no_regeneration(Objects::named("those")),
            Effect::ForEachObject {
                what: Objects::named("those"),
                effect: Box::new(Effect::GainLife {
                    player: PlayerRef::ItsController,
                    amount: Amount::Quantity {
                        of: Objects::Affected,
                        what: Quantity::ManaValue,
                    },
                }),
            },
        ]),
    )
}
