use crate::ids::SPRING_CLEANING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spring Cleaning: Destroy target enchantment. Clash with an opponent. If you win, destroy all enchantments your opponents control. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPRING_CLEANING, "Spring Cleaning", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::clash(),
            // All opponents' enchantments, not only the clashed opponent's.
            Effect::when(
                Condition::won_clash(),
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .opponent_controls(),
                )),
            ),
        ]),
    )
}
