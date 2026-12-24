use crate::ids::OPALINE_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Opaline Sliver: All Slivers have "Whenever this permanent becomes the target of a spell an opponent controls, you may draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPALINE_SLIVER,
        "Opaline Sliver",
        "{1}{W}{U}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::triggered(
                // A spell, not an ability (rule 113.1c).
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .object(ObjectFilter::attached_self())
                        .by(Who::Opponent)
                        .with(EventPredicate::TargetedByAbility(false)),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever this permanent becomes the target of a spell an opponent controls, you may draw a card."),
        ),
    }))
}
