use crate::ids::WIPE_CLEAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wipe Clean: Exile target enchantment.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WIPE_CLEAN, "Wipe Clean", "{1}{W}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{3}"))
}
