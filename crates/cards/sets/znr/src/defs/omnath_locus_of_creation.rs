use crate::helpers::*;
use crate::ids::OMNATH_LOCUS_OF_CREATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, ManaProduce, Objects, PlayerRef,
};
use mtg_engine_core::mana::ManaType::{Blue, Green, Red, White};
use mtg_engine_core::target::ObjectFilter;

// Omnath, Locus of Creation: When Omnath enters, draw a card.
// Landfall — Whenever a land you control enters, you gain 4 life if this is the first time this ability has resolved this turn. If it's the second time, add {R}{G}{W}{U}. If it's the third time, Omnath deals 4 damage to each opponent and each planeswalker you don't control.
pub fn card() -> CardDefinition {
    let nth = |n: i32| Condition::AmountEquals {
        amount: Amount::ThisAbilityResolutionsThisTurn,
        n,
    };
    CardDefinition::creature(
        OMNATH_LOCUS_OF_CREATION,
        "Omnath, Locus of Creation",
        "{R}{G}{W}{U}",
        &["Elemental"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When Omnath enters, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                Effect::when(nth(1), Effect::gain_life(4)),
                Effect::when(
                    nth(2),
                    Effect::produce(ManaProduce::Fixed(vec![Red, Green, White, Blue])),
                ),
                Effect::when(
                    nth(3),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Several(vec![
                            DamageTo::Players(PlayerRef::EachOpponent),
                            DamageTo::Each(
                                ObjectFilter::permanent()
                                    .with_type(mtg_engine_core::card::CardType::Planeswalker)
                                    .opponent_controls(),
                            ),
                        ]),
                        amount: Amount::Fixed(4),
                    },
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, you gain 4 life if this is the first time this ability has resolved this turn. If it's the second time, add {R}{G}{W}{U}. If it's the third time, Omnath deals 4 damage to each opponent and each planeswalker you don't control."),
    )
}
