use crate::helpers::*;
use crate::ids::ZIRILAN_OF_THE_CLAW;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zirilan of the Claw: {1}{R}{R}, {T}: Search your library for a Dragon permanent card, put that card onto the battlefield, then shuffle. That Dragon gains haste until end of turn. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZIRILAN_OF_THE_CLAW,
        "Zirilan of the Claw",
        "{3}{R}{R}",
        &["Lizard", "Shaman"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}{R}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .subtype("Dragon")
                        .any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Land,
                            CardType::Planeswalker,
                            CardType::Battle,
                        ]),
                    1,
                    CardDestination::Battlefield,
                )
                .named("entered"),
                Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
                at_next_end_step(Effect::exile(Objects::named("entered"))),
            ]),
        )
        .with_text("{1}{R}{R}, {T}: Search your library for a Dragon permanent card, put that card onto the battlefield, then shuffle. That Dragon gains haste until end of turn. Exile it at the beginning of the next end step."),
    )
}
