use crate::ids::MERRY_ESQUIRE_OF_ROHAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Merry, Esquire of Rohan: Haste
// Merry has first strike as long as it's equipped.
// Whenever you attack with Merry and another legendary creature, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERRY_ESQUIRE_OF_ROHAN,
        "Merry, Esquire of Rohan",
        "{R}{W}",
        &["Halfling", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self().equipped(true),
        ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::attacked(Who::You)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::ObjectsAtLeast {
                        filter: ObjectFilter::creature()
                            .supertype(Supertype::Legendary)
                            .other(),
                        n: 1,
                    }),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you attack with Merry and another legendary creature, draw a card."),
    )
}
