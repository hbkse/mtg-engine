use crate::helpers::*;
use crate::ids::VISCID_LEMURES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Viscid Lemures: {0}: This creature gets -1/-0 and gains swampwalk until end of turn. (It can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISCID_LEMURES,
        "Viscid Lemures",
        "{4}{B}",
        &["Spirit"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{0}"))],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(-1, 0),
                Effect::gain_keyword(Objects::This, Keyword::Swampwalk),
            ]),
        )
        .with_text("{0}: This creature gets -1/-0 and gains swampwalk until end of turn."),
    )
}
