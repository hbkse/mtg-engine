use crate::helpers::*;
use crate::ids::OMINOUS_ROOST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ominous Roost: When this enchantment enters and whenever you cast a spell from your graveyard, create a 1/1 blue Bird creature token with flying and "This token can block only creatures with flying."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMINOUS_ROOST, "Ominous Roost", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().cast_from(FilterZone::Graveyard).you_own(),
                ),
            ]),
            vec![],
            Effect::create_tokens(token("mid", token_ids::BIRD_1_1_BLUE_FLYING_THIS_CREATURE_CAN), 1),
        )
        .with_text("When this enchantment enters and whenever you cast a spell from your graveyard, create a 1/1 blue Bird creature token with flying and \"This token can block only creatures with flying.\""),
    )
}
