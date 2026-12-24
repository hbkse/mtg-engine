use crate::helpers::*;
use crate::ids::WOODEN_CANE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wooden Cane: When this Equipment enters, create a 2/2 red Mutant creature token, then attach this Equipment to it.
// Equipped creature gets +2/+1.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WOODEN_CANE, "Wooden Cane", "{3}{W}", "{3}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("tmt", token_ids::MUTANT_2_2_RED), 1).named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 2/2 red Mutant creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
