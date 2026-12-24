use crate::helpers::*;
use crate::ids::THALIAS_GEISTCALLER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thalia's Geistcaller: Lifelink
// Whenever you cast a spell from your graveyard, create a 1/1 white Spirit creature token with flying.
// Sacrifice a Spirit: This creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THALIAS_GEISTCALLER, "Thalia's Geistcaller", "{2}{W}", &["Human", "Cleric"], 3, 1)
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            // Your graveyard: only its owner's cards are in it (400.3).
            Trigger::you_cast(
                ObjectFilter::spell()
                    .cast_from(FilterZone::Graveyard)
                    .you_own(),
            ),
            vec![],
            Effect::create_tokens(token("c19", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("Whenever you cast a spell from your graveyard, create a 1/1 white Spirit creature token with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Spirit"),
            )],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("Sacrifice a Spirit: This creature gains indestructible until end of turn."),
    )
}
