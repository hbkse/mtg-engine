use crate::ids::WAX_WANE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wax // Wane
// Wax ({G}, Instant): Target creature gets +2/+2 until end of turn.
// Wane ({W}, Instant): Destroy target enchantment.
pub fn card() -> CardDefinition {
    let id = WAX_WANE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Wax", "{G}")
            .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
        CardDefinition::instant(id, "Wane", "{W}").spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
