use crate::helpers::*;
use crate::ids::SUNSET_PYRAMID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sunset Pyramid: This artifact enters with three brick counters on it.
// {2}, {T}, Remove a brick counter from this artifact: Draw a card.
// {2}, {T}: Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUNSET_PYRAMID, "Sunset Pyramid", "{2}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("brick"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("brick"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Remove a brick counter from this artifact: Draw a card."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::scry(1))
                .with_text("{2}, {T}: Scry 1."),
        )
}
