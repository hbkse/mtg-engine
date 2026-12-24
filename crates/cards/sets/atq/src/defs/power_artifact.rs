use crate::ids::POWER_ARTIFACT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Power Artifact: Enchant artifact
// Enchanted artifact's activated abilities cost {2} less to activate. This effect can't reduce the mana in that cost to less than one mana.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        POWER_ARTIFACT,
        "Power Artifact",
        "{U}{U}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_reduction(ObjectFilter::attached(), Amount::Fixed(2))
            .leaving_at_least(1),
    ))
}
