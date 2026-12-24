use crate::helpers::*;
use crate::ids::TUVASA_THE_SUNLIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tuvasa the Sunlit: Tuvasa gets +1/+1 for each enchantment you control.
// Whenever you cast your first enchantment spell each turn, draw a card.
pub fn card() -> CardDefinition {
    let enchantments = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
        )
    };
    CardDefinition::creature(
        TUVASA_THE_SUNLIT,
        "Tuvasa the Sunlit",
        "{G}{W}{U}",
        &["Merfolk", "Shaman"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: enchantments(),
        toughness: enchantments(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Enchantment),
                1,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast your first enchantment spell each turn, draw a card."),
    )
}
