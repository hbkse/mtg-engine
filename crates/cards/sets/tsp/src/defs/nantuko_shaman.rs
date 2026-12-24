use crate::helpers::*;
use crate::ids::NANTUKO_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nantuko Shaman: When this creature enters, if you control no tapped lands, draw a card.
// Suspend 1—{2}{G}{G} (Rather than cast this card from your hand, you may pay {2}{G}{G} and exile it with a time counter on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NANTUKO_SHAMAN,
        "Nantuko Shaman",
        "{2}{G}",
        &["Insect", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .tapped(true),
            ))),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if you control no tapped lands, draw a card."),
    )
    .suspend(1, "{2}{G}{G}")
}
