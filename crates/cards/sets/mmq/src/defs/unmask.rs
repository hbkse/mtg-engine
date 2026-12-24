use crate::ids::UNMASK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unmask: You may exile a black card from your hand rather than pay this spell's mana cost.
// Target player reveals their hand. You choose a nonland card from it. That player discards that card.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(UNMASK, "Unmask", "{3}{B}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::exile_cards(
                ObjectFilter::card_in_hand().you_own().color(Color::Black),
                1,
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                // Rule 701.20a.
                Effect::Reveal(Objects::Matching(hand())),
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: hand().not_type(CardType::Land),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::DiscardObjects(Objects::named("chosen")),
            ]),
        )
}
