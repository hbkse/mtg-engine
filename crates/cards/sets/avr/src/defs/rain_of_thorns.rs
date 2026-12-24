use crate::ids::RAIN_OF_THORNS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rain of Thorns: Choose one or more —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Destroy target land.
pub fn card() -> CardDefinition {
    let mode = |t: CardType| {
        (
            vec![TargetSpec::object(ObjectFilter::permanent().with_type(t))],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    CardDefinition::sorcery(RAIN_OF_THORNS, "Rain of Thorns", "{4}{G}{G}")
        .modal_choose(
            3,
            false,
            vec![
                mode(CardType::Artifact),
                mode(CardType::Enchantment),
                mode(CardType::Land),
            ],
        )
        .choosing_at_least(1)
}
