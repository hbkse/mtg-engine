use crate::ids::COASTAL_HORNCLAW;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Coastal Hornclaw: Sacrifice a land: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COASTAL_HORNCLAW,
        "Coastal Hornclaw",
        "{4}{U}",
        &["Bird"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Sacrifice a land: This creature gains flying until end of turn."),
    )
}
