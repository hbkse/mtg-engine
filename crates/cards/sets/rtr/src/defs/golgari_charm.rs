use crate::helpers::*;
use crate::ids::GOLGARI_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Golgari Charm: Choose one —
// • All creatures get -1/-1 until end of turn.
// • Destroy target enchantment.
// • Regenerate each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GOLGARI_CHARM, "Golgari Charm", "{B}{G}").modal(vec![
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            Effect::regenerate(Objects::Matching(creatures_you_control())),
        ),
    ])
}
