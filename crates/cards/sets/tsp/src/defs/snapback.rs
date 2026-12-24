use crate::ids::SNAPBACK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::*;

// Snapback: You may exile a blue card from your hand rather than pay this spell's mana cost.
// Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SNAPBACK, "Snapback", "{1}{U}")
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::exile_cards(
                ObjectFilter::card_in_hand().you_own().color(Color::Blue),
                1,
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
