use crate::helpers::*;
use crate::ids::CAVE_IN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Cave-In: You may exile a red card from your hand rather than pay this spell's mana cost.
// Cave-In deals 2 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAVE_IN, "Cave-In", "{3}{R}{R}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::ExileMatching(
                ObjectFilter::card_in_hand().color(Color::Red),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(2),
            },
        )
}
