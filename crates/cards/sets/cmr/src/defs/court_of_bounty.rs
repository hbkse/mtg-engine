use crate::ids::COURT_OF_BOUNTY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Court of Bounty: When this enchantment enters, you become the monarch.
// At the beginning of your upkeep, you may put a land card from your hand onto the battlefield. If you're the monarch, instead you may put a creature or land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    let put_onto_the_battlefield = |types: &[CardType]| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::HandOf(PlayerRef::Controller),
        filter: ObjectFilter::card_in_hand().you_own().any_type(types),
        min: 0,
        max: 1,
        destination: CardDestination::Battlefield,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::enchantment(COURT_OF_BOUNTY, "Court of Bounty", "{2}{G}{G}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // "Instead" is settled as the ability resolves.
                Effect::if_else(
                    Condition::you_are_the_monarch(),
                    put_onto_the_battlefield(&[CardType::Creature, CardType::Land]),
                    put_onto_the_battlefield(&[CardType::Land]),
                ),
            )
            .with_text("At the beginning of your upkeep, you may put a land card from your hand onto the battlefield. If you're the monarch, instead you may put a creature or land card from your hand onto the battlefield."),
        )
}
