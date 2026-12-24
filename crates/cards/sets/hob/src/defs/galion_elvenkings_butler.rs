use crate::helpers::*;
use crate::ids::GALION_ELVENKINGS_BUTLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Galion, Elvenking's Butler: Whenever Galion attacks, choose up to one other target creature you control. Its base power and toughness become equal to Galion's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALION_ELVENKINGS_BUTLER,
        "Galion, Elvenking's Butler",
        "{2}{G}{G}",
        &["Elf", "Advisor"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other()).optional()],
            // Rule 608.2h: Galion's power and toughness as the ability
            // resolves, fixed from then on.
            Effect::set_base_power_toughness(Objects::Target(0), Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }, Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Toughness,
                }, true),
        )
        .with_text("Whenever Galion attacks, choose up to one other target creature you control. Its base power and toughness become equal to Galion's power and toughness until end of turn."),
    )
}
