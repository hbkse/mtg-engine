use crate::helpers::*;
use crate::ids::HYDRA_DISINTEGRATOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// HYDRA Disintegrator: When this Equipment enters, create a 2/1 black Villain creature token with menace, then attach this Equipment to it. (A creature with menace can't be blocked except by two or more creatures.)
// Equipped creature gets +3/+3.
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HYDRA_DISINTEGRATOR, "HYDRA Disintegrator", "{4}{B}", "{4}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("msc", token_ids::VILLAIN), 1).named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 2/1 black Villain creature token with menace, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
