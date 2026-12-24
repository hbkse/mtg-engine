use crate::helpers::*;
use crate::ids::SPYMASTERS_VAULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spymaster's Vault: This land enters tapped unless you control a Swamp.
// {T}: Add {B}.
// {B}, {T}: Target creature you control connives X, where X is the number of creatures that died this turn. (Draw X cards, then discard X cards. Put a +1/+1 counter on that creature for each nonland card discarded this way.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SPYMASTERS_VAULT, "Spymaster's Vault")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Swamp"),
        )))
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(
            Ability::activated(
                vec![mana("{B}"), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::connive_objects_n(
                    Objects::Target(0),
                    Amount::count_this_turn(EventFilter::dies(ObjectFilter::creature())),
                ),
            )
            .with_text("{B}, {T}: Target creature you control connives X, where X is the number of creatures that died this turn."),
        )
}
