use crate::ids::GEOTHERMAL_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Geothermal Kami: When this creature enters, you may return an enchantment you control to its owner's hand. If you do, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEOTHERMAL_KAMI, "Geothermal Kami", "{3}{G}", &["Spirit"], 4, 3)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Rule 608.2d: "you may": up to one.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")).named("returned"),
                // "If you do": one was returned.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("returned"),
                        n: 1,
                    },
                    Effect::gain_life(3),
                ),
            ]))
            .with_text("When this creature enters, you may return an enchantment you control to its owner's hand. If you do, you gain 3 life."),
        )
}
