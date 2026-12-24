use crate::ids::IMPROVISATION_CAPSTONE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Improvisation Capstone: Exile cards from the top of your library until you exile cards with total mana value 4 or greater. You may cast any number of spells from among them without paying their mana costs.
// Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a copy of it from exile without paying its mana cost at the beginning of each of your first main phases.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        IMPROVISATION_CAPSTONE,
        "Improvisation Capstone",
        "{5}{R}{R}",
    )
    .with_subtypes(&["Lesson"])
    .with_keywords(&[Paradigm])
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ExileFromTopUntil {
                player: PlayerRef::Controller,
                until: ExileUntil::TotalManaValueAtLeast(Amount::Fixed(4)),
                with_source: false,
            }
            .named("exiled"),
            Effect::CastAnyNumber {
                what: Objects::Matching(
                    ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                ),
                free: true,
                play_lands: false,
                spells: None,
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
                max: None,
            },
        ]),
    )
}
