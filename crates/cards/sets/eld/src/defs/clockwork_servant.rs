use crate::helpers::*;
use crate::ids::CLOCKWORK_SERVANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Clockwork Servant: Adamant — When this creature enters, if at least three mana of the same color was spent to cast it, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOCKWORK_SERVANT, "Clockwork Servant", "{3}", &["Gnome"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                adamant_any_color(),
                vec![],
                Effect::draw(1),
            )
            .with_text("When this creature enters, if at least three mana of the same color was spent to cast it, draw a card."),
        )
}
