use crate::ids::FLAMESHOT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flameshot: You may discard a Mountain card rather than pay this spell's mana cost.
// Flameshot deals 3 damage divided as you choose among one, two, or three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAMESHOT, "Flameshot", "{3}{R}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().subtype("Mountain"),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            // Rule 601.2d: the division is announced with the targets.
            vec![TargetSpec::creature().divided_among_at_most(3, 3)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
