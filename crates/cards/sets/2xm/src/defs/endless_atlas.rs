use crate::helpers::*;
use crate::ids::ENDLESS_ATLAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Endless Atlas: {2}, {T}: Draw a card. Activate only if you control three or more lands with the same name.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENDLESS_ATLAS, "Endless Atlas", "{2}").with_ability(
        activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::draw(1),
            false,
            false,
            // Rule 201.2a.
            Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                    what: Aggregate::GreatestNumberSharingAName,
                },
                n: 3,
            }),
        )
        .with_text("{2}, {T}: Draw a card. Activate only if you control three or more lands with the same name."),
    )
}
