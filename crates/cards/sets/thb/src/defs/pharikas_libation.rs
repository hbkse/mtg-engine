use crate::ids::PHARIKAS_LIBATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pharika's Libation: Choose one —
// • Target opponent sacrifices a creature of their choice.
// • Target opponent sacrifices an enchantment of their choice.
pub fn card() -> CardDefinition {
    let sacrifice = |filter: ObjectFilter| {
        (
            vec![TargetSpec::opponent()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter,
                count: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::instant(PHARIKAS_LIBATION, "Pharika's Libation", "{2}{B}").modal(vec![
        sacrifice(ObjectFilter::creature()),
        sacrifice(ObjectFilter::permanent().with_type(CardType::Enchantment)),
    ])
}
