use crate::ids::JOKULMORDER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Jokulmorder: Trample
// This creature enters tapped.
// When this creature enters, sacrifice it unless you sacrifice five lands.
// This creature doesn't untap during your untap step.
// Whenever you play an Island, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOKULMORDER,
        "Jokulmorder",
        "{4}{U}{U}{U}",
        &["Leviathan"],
        12,
        12,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::SacrificeSeveral {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                count: 5,
            },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::attached_self(),
            )))),
        })
        .with_text("When this creature enters, sacrifice it unless you sacrifice five lands."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::LandPlayed)
                    .by(Who::You)
                    .object(ObjectFilter::permanent().subtype("Island")),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you play an Island, you may untap this creature."),
    )
}
