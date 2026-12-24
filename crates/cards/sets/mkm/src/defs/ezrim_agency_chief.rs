use crate::helpers::*;
use crate::ids::EZRIM_AGENCY_CHIEF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ezrim, Agency Chief: Flying
// When Ezrim enters, investigate twice. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {1}, Sacrifice an artifact: Ezrim gains your choice of vigilance, lifelink, or hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZRIM_AGENCY_CHIEF,
        "Ezrim, Agency Chief",
        "{1}{W}{W}{U}{U}",
        &["Archon", "Detective"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::investigate(),
            Effect::investigate(),
        ]))
        .with_text("When Ezrim enters, investigate twice."),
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
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                Effect::gain_keyword(Objects::This, Keyword::Hexproof),
            ]),
        )
        .with_text("{1}, Sacrifice an artifact: Ezrim gains your choice of vigilance, lifelink, or hexproof until end of turn."),
    )
}
