use crate::helpers::*;
use crate::ids::RENEGADE_RALLIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Renegade Rallier: Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, return target permanent card with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENEGADE_RALLIER,
        "Renegade Rallier",
        "{1}{G}{W}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            revolt(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_own()
                    .max_mana_value(2),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, return target permanent card with mana value 2 or less from your graveyard to the battlefield."),
    )
}
