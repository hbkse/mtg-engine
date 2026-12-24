use crate::helpers::*;
use crate::ids::ANCESTRAL_BLADE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ancestral Blade: When this Equipment enters, create a 1/1 white Soldier creature token, then attach this Equipment to it.
// Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ANCESTRAL_BLADE, "Ancestral Blade", "{1}{W}", "{1}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("m20", token_ids::SOLDIER_1_1_WHITE), 1).named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 1/1 white Soldier creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
