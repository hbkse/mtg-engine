use crate::helpers::*;
use crate::ids::INCITE_REBELLION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Incite Rebellion: For each player, Incite Rebellion deals damage to that player and each creature that player controls equal to the number of creatures they control.
pub fn card() -> CardDefinition {
    // Rule 120.4d: one instruction, all the damage at once; two players.
    let part = |player: PlayerRef, creatures: ObjectFilter| {
        let n = count(creatures.clone());
        vec![
            (DamageTo::Players(player), n.clone()),
            (DamageTo::Each(creatures), n),
        ]
    };
    CardDefinition::sorcery(INCITE_REBELLION, "Incite Rebellion", "{4}{R}{R}").spell(
        vec![],
        Effect::damage_at_once(
            Objects::This,
            [
                part(PlayerRef::Controller, creatures_you_control()),
                part(PlayerRef::EachOpponent, opponents_creatures()),
            ]
            .concat(),
        ),
    )
}
