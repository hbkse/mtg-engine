use crate::helpers::*;
use crate::ids::BLOOD_CHIN_FANATIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blood-Chin Fanatic: {1}{B}, Sacrifice another Warrior creature: Target player loses X life and you gain X life, where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::PaidForCost,
        what: Quantity::Power,
    };
    CardDefinition::creature(BLOOD_CHIN_FANATIC, "Blood-Chin Fanatic", "{1}{B}{B}", &["Orc", "Warrior"], 3, 3)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::SacrificeMatching(creatures_you_control().subtype("Warrior").other())],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::LoseLife { player: PlayerRef::Target(0), amount: x() },
                Effect::GainLife { player: PlayerRef::Controller, amount: x() },
            ]),
        )
        .with_text("{1}{B}, Sacrifice another Warrior creature: Target player loses X life and you gain X life, where X is the sacrificed creature's power."),
    )
}
