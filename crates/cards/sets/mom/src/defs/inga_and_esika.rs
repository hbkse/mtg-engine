use crate::helpers::*;
use crate::ids::INGA_AND_ESIKA;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Inga and Esika: Creatures you control have vigilance and "{T}: Add one mana of any color. Spend this mana only to cast a creature spell."
// Whenever you cast a creature spell, if three or more mana from creatures was spent to cast it, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INGA_AND_ESIKA,
        "Inga and Esika",
        "{2}{G}{U}",
        &["Human", "God"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(creatures_you_control(), Vigilance))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                },
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().with_type(mtg_engine_core::card::CardType::Creature)),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast(ObjectFilter::spell().with_type(mtg_engine_core::card::CardType::Creature)),
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaFromSourcesSpentToCast(ObjectFilter::creature()),
                },
                n: 3,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a creature spell, if three or more mana from creatures was spent to cast it, draw a card."),
    )
}
