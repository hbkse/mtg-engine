use crate::ids::WILD_SWING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wild Swing: Choose three target nonenchantment permanents. Destroy one of them at random.
pub fn card() -> CardDefinition {
    let target = || TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Enchantment));
    CardDefinition::sorcery(WILD_SWING, "Wild Swing", "{3}{R}").spell(
        vec![target(), target(), target()],
        Effect::seq(vec![
            // Rule 608.2d: the random choice is made as it resolves, among
            // the targets still legal.
            Effect::ChooseAtRandom {
                among: Objects::EachTarget,
                filter: ObjectFilter::permanent(),
                count: 1,
            }
            .named("chosen"),
            Effect::Destroy(Objects::named("chosen")),
        ]),
    )
}
