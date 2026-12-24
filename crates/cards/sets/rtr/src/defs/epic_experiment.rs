use crate::helpers::*;
use crate::ids::EPIC_EXPERIMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Epic Experiment: Exile the top X cards of your library. You may cast instant and sorcery spells with mana value X or less from among them without paying their mana costs. Then put all cards exiled this way that weren't cast into your graveyard.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::sorcery(EPIC_EXPERIMENT, "Epic Experiment", "{X}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::X),
            })
            .named("exiled"),
            Effect::CastAnyNumber {
                what: Objects::Matching(exiled()),
                free: true,
                max: None,
                play_lands: false,
                spells: Some(instant_or_sorcery_spell().max_mana_value_amount(Amount::X)),
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
            },
            Effect::PutIntoGraveyard(Objects::Matching(exiled())),
        ]),
    )
}
