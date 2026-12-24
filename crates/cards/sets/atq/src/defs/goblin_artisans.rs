use crate::ids::GOBLIN_ARTISANS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Goblin Artisans: {T}: Flip a coin. If you win the flip, draw a card. If you lose the flip, counter target artifact spell you control that isn't the target of an ability from another creature named Goblin Artisans.
pub fn card() -> CardDefinition {
    let another = || ObjectFilter::creature().other().named("Goblin Artisans");
    CardDefinition::creature(
        GOBLIN_ARTISANS,
        "Goblin Artisans",
        "{R}",
        &["Goblin", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .except(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with(Predicate::TargetOfAbilityFrom(Box::new(another()))),
                    ),
            )],
            Effect::flip_coin(Some(Effect::draw(1)), Some(Effect::counter(0))),
        )
        .with_text("{T}: Flip a coin. If you win the flip, draw a card. If you lose the flip, counter target artifact spell you control that isn't the target of an ability from another creature named Goblin Artisans."),
    )
}
