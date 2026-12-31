use crate::helpers::*;
use crate::ids::NYLEAS_COLOSSUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nylea's Colossus: Constellation — Whenever this creature or another enchantment you control enters, double target creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NYLEAS_COLOSSUS, "Nylea's Colossus", "{6}{G}", &["Giant"], 6, 6)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                constellation_with_this(),
                vec![TargetSpec::creature()],
                // Rules 701.10a-b: +X/+Y, X and Y its power and toughness.
                Effect::double_power_toughness(Objects::Target(0)),
            )
            .with_text("Constellation — Whenever this creature or another enchantment you control enters, double target creature's power and toughness until end of turn."),
        )
}
