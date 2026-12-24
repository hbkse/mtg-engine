use crate::ids::BRUTAL_SUPPRESSION;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Brutal Suppression: Activated abilities of nontoken Rebels cost an additional "Sacrifice a land" to activate.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRUTAL_SUPPRESSION, "Brutal Suppression", "{R}").with_ability(
        Ability::Static(
            StaticAbility::activation_cost_increase(
                ObjectFilter::permanent().subtype("Rebel").token(false),
                "{0}",
            )
            .plus_costs(vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )]),
        ),
    )
}
