use crate::helpers::*;
use crate::ids::BLAZING_SHOAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Blazing Shoal: You may exile a red card with mana value X from your hand rather than pay this spell's mana cost.
// Target creature gets +X/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLAZING_SHOAL, "Blazing Shoal", "{X}{R}{R}")
        .with_subtypes(&["Arcane"])
        .with_ability(shoal_cost(Color::Red))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
        )
}
