use crate::helpers::*;
use crate::ids::SEED_GUARDIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Seed Guardian: Reach
// When this creature dies, create an X/X green Elemental creature token, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEED_GUARDIAN, "Seed Guardian", "{2}{G}{G}", &["Elemental"], 3, 4)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![],
                Effect::sized_tokens(
                    token("ogw", token_ids::ELEMENTAL_X_X_GREEN),
                    Amount::Fixed(1),
                    count(creature_card_in_your_graveyard()),
                ),
            )
            .with_text("When this creature dies, create an X/X green Elemental creature token, where X is the number of creature cards in your graveyard."),
        )
}
