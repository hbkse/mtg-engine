use crate::helpers::*;
use crate::ids::SASAYA_OROCHI_ASCENDANT_SASAYAS_ESSENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sasaya, Orochi Ascendant: Reveal your hand: If you have seven or more land cards in your hand, flip Sasaya.
// // Sasaya's Essence: Whenever a land you control is tapped for mana, add an additional one mana of any type that land produced for each other land you control with the same name as it.
pub fn card() -> CardDefinition {
    let land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::creature(SASAYA_OROCHI_ASCENDANT_SASAYAS_ESSENCE, "Sasaya, Orochi Ascendant", "{1}{G}{G}", &["Snake", "Monk"], 2, 3)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::RevealHand],
            vec![],
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_hand().you_control().with_type(CardType::Land)),
                    n: 7,
                },
                Effect::Flip(Objects::This),
            ),
        )
        .with_text("Reveal your hand: If you have seven or more land cards in your hand, flip Sasaya."),
    )
    .flips_into(
        CardDefinition::enchantment(SASAYA_OROCHI_ASCENDANT_SASAYAS_ESSENCE, "Sasaya's Essence", "").legendary().with_ability(
            // Rule 605.1b: a triggered mana ability.
            Ability::triggered(
                Trigger::TappedForMana(land()),
                vec![],
                Effect::produce(ManaProduce::AnyOfTypesProduced {
                    count: count(land().same_name_as(Objects::Triggering).other_than(Objects::Triggering)),
                }),
            )
            .with_text("Whenever a land you control is tapped for mana, add an additional one mana of any type that land produced for each other land you control with the same name as it."),
        ),
    )
}
