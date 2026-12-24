use crate::helpers::*;
use crate::ids::NIMBLEWRIGHT_SCHEMATIC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Nimblewright Schematic: When this artifact enters or is put into a graveyard from the battlefield, create a 1/1 colorless Construct artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NIMBLEWRIGHT_SCHEMATIC, "Nimblewright Schematic", "{2}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
            ]),
            vec![],
            Effect::create_tokens(token("clb", token_ids::CONSTRUCT_1_1_COLORLESS_ARTIFACT), 1),
        )
        .with_text("When this artifact enters or is put into a graveyard from the battlefield, create a 1/1 colorless Construct artifact creature token."),
    )
}
