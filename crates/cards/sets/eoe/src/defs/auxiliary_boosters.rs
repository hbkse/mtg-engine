use crate::helpers::*;
use crate::ids::AUXILIARY_BOOSTERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Auxiliary Boosters: When this Equipment enters, create a 2/2 colorless Robot artifact creature token and attach this Equipment to it.
// Equipped creature gets +1/+2 and has flying.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(AUXILIARY_BOOSTERS, "Auxiliary Boosters", "{4}{W}", "{3}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("eoe", token_ids::ROBOT_2_2_COLORLESS), 1).named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 2/2 colorless Robot artifact creature token and attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
