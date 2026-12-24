use crate::helpers::*;
use crate::ids::WARCHANTER_SKALD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Warchanter Skald: Whenever this creature becomes tapped, if it's enchanted or equipped, create a 2/1 red Dwarf Berserker creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARCHANTER_SKALD,
        "Warchanter Skald",
        "{2}{W}",
        &["Dwarf", "Cleric"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            Condition::Any(vec![
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().enchanted(true),
                },
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().equipped(true),
                },
            ]),
            vec![],
            Effect::create_tokens(token("khm", token_ids::DWARF_BERSERKER), 1),
        )
        .with_text("Whenever this creature becomes tapped, if it's enchanted or equipped, create a 2/1 red Dwarf Berserker creature token."),
    )
}
