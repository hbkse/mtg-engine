use crate::ids::SOUL_SPIKE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Spike: You may exile two black cards from your hand rather than pay this spell's mana cost.
// Soul Spike deals 4 damage to any target and you gain 4 life.
pub fn card() -> CardDefinition {
    let black_card = || Cost::ExileMatching(ObjectFilter::card_in_hand().color(Color::Black));
    CardDefinition::instant(SOUL_SPIKE, "Soul Spike", "{5}{B}{B}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(4)]),
        )
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::parse("{0}").unwrap(),
            condition: None,
            additional: vec![black_card(), black_card()],
            spend_only_mana_from: None,
        })
}
