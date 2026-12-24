use crate::helpers::*;
use crate::ids::MAXIMUS_KNIGHT_APPARENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Maximus, Knight Apparent: Trample
// When Maximus enters, you may search your library for an Equipment card with mana value 2, reveal it, put it into your hand, then shuffle.
// {1}, Sacrifice an artifact: You get {E}{E} (two energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAXIMUS_KNIGHT_APPARENT, "Maximus, Knight Apparent", "{3}{R}", &["Human", "Knight"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library()
                        .subtype("Equipment")
                        .mana_value(2),
                    1,
                    CardDestination::Hand,
                )),
            })
            .with_text("When Maximus enters, you may search your library for an Equipment card with mana value 2, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                ],
                vec![],
                Effect::energy(PlayerRef::Controller, 2),
            )
            .with_text("{1}, Sacrifice an artifact: You get {E}{E} (two energy counters)."),
        )
}
