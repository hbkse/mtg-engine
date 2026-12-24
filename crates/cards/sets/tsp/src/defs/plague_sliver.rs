use crate::ids::PLAGUE_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Plague Sliver: All Slivers have "At the beginning of your upkeep, this permanent deals 1 damage to you."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUE_SLIVER,
        "Plague Sliver",
        "{2}{B}{B}",
        &["Sliver"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        // Every player's Slivers; each deals damage to its own controller.
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, this permanent deals 1 damage to you."),
        ),
    }))
}
