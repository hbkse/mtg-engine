use crate::ids::UNDERWORLD_BREACH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Underworld Breach: Each nonland card in your graveyard has escape. The escape cost is equal to the card's mana cost plus exile three other cards from your graveyard. (You may cast cards from your graveyard for their escape cost.)
// At the beginning of the end step, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNDERWORLD_BREACH, "Underworld Breach", "{1}{R}")
        // Rules 702.138a / 613.1f: a granted escape.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .not_type(CardType::Land),
            ability: Box::new(Ability::escape_equal_to_mana_cost(3)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of the end step, sacrifice this enchantment."),
        )
}
