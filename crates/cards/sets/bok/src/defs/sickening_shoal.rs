use crate::helpers::*;
use crate::ids::SICKENING_SHOAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Sickening Shoal: You may exile a black card with mana value X from your hand rather than pay this spell's mana cost.
// Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SICKENING_SHOAL, "Sickening Shoal", "{X}{B}{B}")
        .with_subtypes(&["Arcane"])
        .with_ability(shoal_cost(Color::Black))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(Amount::X), -1),
                toughness: Amount::Scaled(Box::new(Amount::X), -1),
            },
        )
}
