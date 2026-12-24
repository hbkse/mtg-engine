use crate::ids::STORMWATCH_EAGLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stormwatch Eagle: Flying
// Sacrifice a land: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMWATCH_EAGLE,
        "Stormwatch Eagle",
        "{3}{U}",
        &["Bird"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Sacrifice a land: Return this creature to its owner's hand."),
    )
}
