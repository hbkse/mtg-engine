use crate::helpers::*;
use crate::ids::MS_MARVEL_KAMALA_KHAN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ms. Marvel, Kamala Khan: Reach, vigilance
// You have no maximum hand size.
// Embiggen Fist — Whenever you cast a spell that targets a creature you control, draw a card. Until end of turn, Ms. Marvel gains "Ms. Marvel's base power is equal to the number of cards in your hand."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MS_MARVEL_KAMALA_KHAN,
        "Ms. Marvel, Kamala Khan",
        "{2}{U}",
        &["Mutant", "Inhuman", "Hero"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Reach, Vigilance])
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().targeting(creatures_you_control())),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // Rule 604.3a: a gained ability setting base power isn't
                // characteristic-defining; it applies in layer 7b.
                Effect::gain_ability(
                    Objects::This,
                    Ability::Static(StaticAbility::SetsBasePowerToughness {
                        power: Some(count(ObjectFilter::card_in_hand().you_control())),
                        toughness: None,
                    }),
                ),
            ]),
        )
        .with_text("Embiggen Fist — Whenever you cast a spell that targets a creature you control, draw a card. Until end of turn, Ms. Marvel gains \"Ms. Marvel's base power is equal to the number of cards in your hand.\""),
    )
}
