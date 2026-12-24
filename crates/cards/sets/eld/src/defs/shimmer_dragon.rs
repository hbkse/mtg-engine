use crate::helpers::*;
use crate::ids::SHIMMER_DRAGON;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Shimmer Dragon: Flying
// As long as you control four or more artifacts, this creature has hexproof. (It can't be the target of spells or abilities your opponents control.)
// Tap two untapped artifacts you control: Draw a card.
pub fn card() -> CardDefinition {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        SHIMMER_DRAGON,
        "Shimmer Dragon",
        "{4}{U}{U}",
        &["Dragon"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        control_at_least(artifacts(), 4),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                artifacts().you_control().tapped(false),
                2,
            )],
            vec![],
            Effect::draw(1),
        )
        .with_text("Tap two untapped artifacts you control: Draw a card."),
    )
}
