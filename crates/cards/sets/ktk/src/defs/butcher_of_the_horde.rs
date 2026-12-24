use crate::ids::BUTCHER_OF_THE_HORDE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Butcher of the Horde: Flying
// Sacrifice another creature: This creature gains your choice of vigilance, lifelink, or haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUTCHER_OF_THE_HORDE,
        "Butcher of the Horde",
        "{1}{R}{W}{B}",
        &["Demon"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature().other())],
            vec![],
            // Rule 608.2d: the choice is made as it resolves.
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                Effect::gain_keyword(Objects::This, Keyword::Haste),
            ]),
        )
        .with_text("Sacrifice another creature: This creature gains your choice of vigilance, lifelink, or haste until end of turn."),
    )
}
