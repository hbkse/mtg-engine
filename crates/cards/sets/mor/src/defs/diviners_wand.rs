use crate::helpers::*;
use crate::ids::DIVINERS_WAND;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Diviner's Wand: Equipped creature has "Whenever you draw a card, this creature gets +1/+1 and gains flying until end of turn" and "{4}: Draw a card."
// Whenever a Wizard creature enters, you may attach this Equipment to it.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DIVINERS_WAND, "Diviner's Wand", "{3}", "{3}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Wizard", "Equipment"])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::draws(Who::You, None),
                    vec![],
                    Effect::seq(vec![
                        Effect::pump_self(1, 1),
                        Effect::gain_keyword(Objects::This, Keyword::Flying),
                    ]),
                )
                .with_text("Whenever you draw a card, this creature gets +1/+1 and gains flying until end of turn"),
            ),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(vec![mana("{4}")], vec![], Effect::draw(1))
                    .with_text("{4}: Draw a card."),
            ),
        }))
        .with_ability(attach_on_enters("Wizard"))
}
