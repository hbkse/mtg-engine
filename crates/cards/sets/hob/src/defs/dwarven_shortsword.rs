use crate::helpers::*;
use crate::ids::DWARVEN_SHORTSWORD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dwarven Shortsword: When this Equipment enters, create a 2/2 red Dwarf creature token, then attach this Equipment to it.
// Equipped creature gets +1/+2.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DWARVEN_SHORTSWORD, "Dwarven Shortsword", "{3}{W}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("hob", token_ids::DWARF_2_2_RED), 1).named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 2/2 red Dwarf creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
}
