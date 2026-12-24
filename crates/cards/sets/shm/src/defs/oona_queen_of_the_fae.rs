use crate::helpers::*;
use crate::ids::OONA_QUEEN_OF_THE_FAE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Oona, Queen of the Fae: Flying
// {X}{U/B}: Choose a color. Target opponent exiles the top X cards of their library. For each card of the chosen color exiled this way, create a 1/1 blue and black Faerie Rogue creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OONA_QUEEN_OF_THE_FAE,
        "Oona, Queen of the Fae",
        "{3}{U/B}{U/B}{U/B}",
        &["Faerie", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{X}{U/B}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                // Rule 608.2d: the color is chosen as it resolves.
                Effect::ChooseColor,
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::X),
                }).named("exiled"),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("shm", token_ids::FAERIE_ROGUE_1_1_BLUE_BLACK),
                    count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("exiled"))
                            .chosen_color(),
                    ),
                ),
            ]),
        )
        .with_text("{X}{U/B}: Choose a color. Target opponent exiles the top X cards of their library. For each card of the chosen color exiled this way, create a 1/1 blue and black Faerie Rogue creature token with flying."),
    )
}
