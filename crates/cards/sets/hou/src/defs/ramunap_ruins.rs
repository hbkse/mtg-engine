use crate::helpers::*;
use crate::ids::RAMUNAP_RUINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Ramunap Ruins: {T}: Add {C}.
// {T}, Pay 1 life: Add {R}.
// {2}{R}{R}, {T}, Sacrifice a Desert: This land deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::land(RAMUNAP_RUINS, "Ramunap Ruins")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::add_mana(ManaType::Red),
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{R}{R}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Desert").you_control(),
                    ),
                ],
                vec![],
                damage_each_opponent(2),
            )
            .with_text(
                "{2}{R}{R}, {T}, Sacrifice a Desert: This land deals 2 damage to each opponent.",
            ),
        )
}
