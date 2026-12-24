use crate::helpers::*;
use crate::ids::HEADSPLITTER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Headsplitter: When this Equipment enters, create a 1/1 black Assassin creature token with menace, then attach this Equipment to it.
// Equipped creature gets +1/+0.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEADSPLITTER, "Headsplitter", "{1}{R}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("acr", token_ids::ASSASSIN_1_1_BLACK_MENACE), 1)
                    .named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 1/1 black Assassin creature token with menace, then attach this Equipment to it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
}
