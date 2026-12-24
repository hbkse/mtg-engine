use crate::ids::DEADBRIDGE_CHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Deadbridge Chant: When this enchantment enters, mill ten cards.
// At the beginning of your upkeep, choose a card at random in your graveyard. If it's a creature card, put it onto the battlefield. Otherwise, put it into your hand.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::enchantment(DEADBRIDGE_CHANT, "Deadbridge Chant", "{4}{B}{G}").with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(10),
        })
        .with_text("When this enchantment enters, mill ten cards."),
    )
    .with_ability(
        // Rule 608.2d / 700.2: chosen as the ability resolves, not targeted.
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(yours()),
                    filter: yours(),
                    count: 1,
                }.named("chosen"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: yours().with_type(CardType::Creature),
                    },
                    Effect::put_onto_battlefield(Objects::named("chosen")),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, choose a card at random in your graveyard. If it's a creature card, put it onto the battlefield. Otherwise, put it into your hand."),
    )
}
