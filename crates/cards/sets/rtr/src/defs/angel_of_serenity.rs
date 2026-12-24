use crate::ids::ANGEL_OF_SERENITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Angel of Serenity: Flying
// When this creature enters, you may exile up to three other target creatures from the battlefield and/or creature cards from graveyards.
// When this creature leaves the battlefield, return the exiled cards to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGEL_OF_SERENITY, "Angel of Serenity", "{4}{W}{W}{W}", &["Angel"], 5, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::creature().other(),
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    ]),
                )
                .up_to(Amount::Fixed(3))],
                // Rule 607.2a: linked to the leaves-the-battlefield ability.
                Effect::Optional {
                    effect: Box::new(Effect::ExileWithSource(Objects::EachTarget)),
                },
            )
            .with_text("When this creature enters, you may exile up to three other target creatures from the battlefield and/or creature cards from graveyards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::card_in_exile().exiled_with_source(),
                )),
            )
            .with_text("When this creature leaves the battlefield, return the exiled cards to their owners' hands."),
        )
}
