use crate::helpers::token;
use crate::ids::GENERAL_FERROUS_ROKIRIC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// General Ferrous Rokiric: Hexproof from monocolored (This creature can't be the target of monocolored spells or abilities your opponents control.)
// Whenever you cast a multicolored spell, create a 4/4 red and white Golem artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GENERAL_FERROUS_ROKIRIC, "General Ferrous Rokiric", "{1}{R}{W}", &["Human", "Soldier"], 3, 1)
        .legendary()
        .with_ability(Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).monocolored()))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().multicolored()),
                vec![],
                Effect::create_tokens(token("mh2", token_ids::GOLEM_4_4_WHITE_RED), 1),
            )
            .with_text("Whenever you cast a multicolored spell, create a 4/4 red and white Golem artifact creature token."),
        )
}
