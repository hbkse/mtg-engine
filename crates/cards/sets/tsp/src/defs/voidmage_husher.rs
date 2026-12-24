use crate::ids::VOIDMAGE_HUSHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Voidmage Husher: Flash
// When this creature enters, counter target activated ability. (Mana abilities can't be targeted.)
// Whenever you cast a spell, you may return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOIDMAGE_HUSHER,
        "Voidmage Husher",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::with_filter(
                TargetFilter::stack_ability(ControllerFilter::Any).activated_only(),
            )],
            Effect::counter(0),
        )
        .with_text("When this creature enters, counter target activated ability."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Whenever you cast a spell, you may return this creature to its owner's hand."),
    )
}
