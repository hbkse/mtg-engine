use crate::helpers::*;
use crate::ids::PRIZED_STATUE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Prized Statue: When this artifact enters or is put into a graveyard from the battlefield, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PRIZED_STATUE, "Prized Statue", "{2}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
            ]),
            vec![],
            Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
        )
        .with_text("When this artifact enters or is put into a graveyard from the battlefield, create a Treasure token."),
    )
}
