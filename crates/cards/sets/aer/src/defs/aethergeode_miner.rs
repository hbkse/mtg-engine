use crate::ids::AETHERGEODE_MINER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Aethergeode Miner: Whenever this creature attacks, you get {E}{E} (two energy counters).
// Pay {E}{E}: Exile this creature, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERGEODE_MINER,
        "Aethergeode Miner",
        "{1}{W}",
        &["Dwarf", "Scout"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::energy(PlayerRef::Controller, 2),
        )
        .with_text("Whenever this creature attacks, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(2)],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                // Rule 400.7: it returns as a new object.
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("Pay {E}{E}: Exile this creature, then return it to the battlefield under its owner's control."),
    )
}
