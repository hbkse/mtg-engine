use crate::ids::BARRIER_BREACH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Barrier Breach: Exile up to three target enchantments.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(BARRIER_BREACH, "Barrier Breach", "{2}{G}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment))
                    .up_to(Amount::Fixed(3)),
            ],
            Effect::exile(Objects::EachTarget),
        )
}
