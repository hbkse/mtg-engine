use crate::helpers::*;
use crate::ids::TESHAR_ANCESTORS_APOSTLE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Teshar, Ancestor's Apostle: Flying
// Whenever you cast a historic spell, return target creature card with mana value 3 or less from your graveyard to the battlefield. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TESHAR_ANCESTORS_APOSTLE,
        "Teshar, Ancestor's Apostle",
        "{3}{W}",
        &["Bird", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Whenever you cast a historic spell, return target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
