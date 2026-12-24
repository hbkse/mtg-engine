use crate::ids::DISTENDED_MINDBENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::*;
use mtg_engine_core::target::Together;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Distended Mindbender: Emerge {5}{B}{B} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, target opponent reveals their hand. You choose from it a nonland card with mana value 3 or less and a card with mana value 4 or greater. That player discards those cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DISTENDED_MINDBENDER, "Distended Mindbender", "{8}", &["Eldrazi", "Insect"], 5, 5)
    .with_ability(Ability::emerge("{5}{B}{B}"))
    .with_ability(
        Ability::triggered(Trigger::you_cast_this_spell(), vec![TargetSpec::opponent()],
                // Rule 608.2d: one of each description, as many as there
                // are, discarded together.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 2,
                    max: 2,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![Together::EachMatchesADifferent(vec![
                        ObjectFilter::card_in_hand()
                            .not_type(CardType::Land)
                            .with(Predicate::ManaValue { min: None, max: Some(3) }),
                        ObjectFilter::card_in_hand()
                            .with(Predicate::ManaValue { min: Some(4), max: None }),
                    ])],
                })
            .with_text("When you cast this spell, target opponent reveals their hand. You choose from it a nonland card with mana value 3 or less and a card with mana value 4 or greater. That player discards those cards."),
    )
}
