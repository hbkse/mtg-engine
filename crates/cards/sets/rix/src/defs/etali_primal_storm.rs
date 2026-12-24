use crate::ids::ETALI_PRIMAL_STORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Etali, Primal Storm: Whenever Etali attacks, exile the top card of each player's library, then you may cast any number of spells from among those cards without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETALI_PRIMAL_STORM,
        "Etali, Primal Storm",
        "{4}{R}{R}",
        &["Elder", "Dinosaur"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::when_attacks(Effect::seq(vec![
        Effect::exile(Objects::TopOfLibrary {
            of: PlayerRef::EachPlayer,
            count: Box::new(Amount::Fixed(1)),
        }).named("exiled"),
        // Rule 608.2g: the spells are cast as part of this resolution, so
        // a card's type doesn't limit when (601.3b); what isn't cast stays.
        Effect::CastAnyNumber {
            what: Objects::Matching(ObjectFilter::card_in_exile().among(Objects::named("exiled"))),
            free: true,
            play_lands: false,
            spells: None,
            max_total_mana_value: None,
            exiled_instead_of_graveyard: false,
            max: None,
        },
    ])).with_text("Whenever Etali attacks, exile the top card of each player's library, then you may cast any number of spells from among those cards without paying their mana costs."))
}
