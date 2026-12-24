use crate::helpers::*;
use crate::ids::LETTER_OF_ACCEPTANCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Letter of Acceptance: {T}: Add one mana of any color.
// {2}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LETTER_OF_ACCEPTANCE, "Letter of Acceptance", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
