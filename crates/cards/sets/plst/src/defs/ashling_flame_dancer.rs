use crate::helpers::*;
use crate::ids::ASHLING_FLAME_DANCER;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, ManaProduce, Objects, PlayerRef,
};
use mtg_engine_core::mana::ManaType;

// Ashling, Flame Dancer: You don't lose unspent red mana as steps and phases end.
// Magecraft — Whenever you cast or copy an instant or sorcery spell, discard a card, then draw a card. If this is the second time this ability has resolved this turn, Ashling deals 2 damage to each opponent and each creature they control. If it's the third time, add {R}{R}{R}{R}.
pub fn card() -> CardDefinition {
    let nth = |n: i32| Condition::AmountEquals {
        amount: Amount::ThisAbilityResolutionsThisTurn,
        n,
    };
    CardDefinition::creature(
        ASHLING_FLAME_DANCER,
        "Ashling, Flame Dancer",
        "{2}{R}{R}",
        &["Elemental", "Shaman"],
        4,
        4,
    )
    .legendary()
    // Rule 106.4.
    .with_ability(Ability::Static(StaticAbility::KeepUnspentMana {
        mana: Some(ManaType::Red),
        who: Who::You,
    }))
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![],
            Effect::seq(vec![
                discard(1),
                Effect::draw(1),
                Effect::when(
                    nth(2),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Several(vec![
                            DamageTo::Players(PlayerRef::EachOpponent),
                            DamageTo::Each(opponents_creatures()),
                        ]),
                        amount: Amount::Fixed(2),
                    },
                ),
                Effect::when(
                    nth(3),
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::Red; 4])),
                ),
            ]),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, discard a card, then draw a card. If this is the second time this ability has resolved this turn, Ashling deals 2 damage to each opponent and each creature they control. If it's the third time, add {R}{R}{R}{R}."),
    )
}
