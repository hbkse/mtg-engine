use crate::helpers::*;
use crate::ids::HELIOS_ONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::TargetSpec;

// HELIOS One: {T}: Add {C}.
// {1}, {T}: You get {E} (an energy counter).
// {3}, {T}, Pay X {E}, Sacrifice this land: Destroy target nonland permanent with mana value X. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let mana = |cost: &str| Cost::Mana(ManaCost::parse(cost).unwrap());
    CardDefinition::land(HELIOS_ONE, "HELIOS One")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("{1}, {T}: You get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::activated_sorcery(
                // Rules 107.3a / 601.2b: X is announced before the target.
                vec![mana("{3}"), Cost::Tap, Cost::PayEnergyAmount(Amount::X), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    nonland_permanent().mana_value_amount(Amount::X),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{3}, {T}, Pay X {E}, Sacrifice this land: Destroy target nonland permanent with mana value X. Activate only as a sorcery."),
        )
}
