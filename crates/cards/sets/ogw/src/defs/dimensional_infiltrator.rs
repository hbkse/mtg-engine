use crate::helpers::*;
use crate::ids::DIMENSIONAL_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dimensional Infiltrator: Devoid (This card has no color.)
// Flash
// Flying
// {1}{C}: Target opponent exiles the top card of their library. If it's a land card, you may return this creature to its owner's hand. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIMENSIONAL_INFILTRATOR, "Dimensional Infiltrator", "{1}{U}", &["Eldrazi"], 2, 1)
        .devoid()
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{C}")],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::ReturnToHand(Objects::This)),
                        },
                    ),
                ]),
            )
            .with_text("{1}{C}: Target opponent exiles the top card of their library. If it's a land card, you may return this creature to its owner's hand. ({C} represents colorless mana.)"),
        )
}
