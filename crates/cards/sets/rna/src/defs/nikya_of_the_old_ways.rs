use crate::ids::NIKYA_OF_THE_OLD_WAYS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Nikya of the Old Ways: You can't cast noncreature spells.
// Whenever you tap a land for mana, add one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIKYA_OF_THE_OLD_WAYS,
        "Nikya of the Old Ways",
        "{3}{R}{G}",
        &["Centaur", "Druid"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().not_type(CardType::Creature),
        casters: Who::You,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            vec![],
            Effect::produce(ManaProduce::OneOfTypesProduced),
        )
        .with_text(
            "Whenever you tap a land for mana, add one mana of any type that land produced.",
        ),
    )
}
