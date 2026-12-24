use crate::helpers::*;
use crate::ids::BINDING_THE_OLD_GODS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Binding the Old Gods: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy target nonland permanent an opponent controls.
// II — Search your library for a Forest card, put it onto the battlefield tapped, then shuffle.
// III — Creatures you control gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(BINDING_THE_OLD_GODS, "Binding the Old Gods", "{2}{B}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Destroy target nonland permanent an opponent controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Forest"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("II — Search your library for a Forest card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Deathtouch),
            )
            .with_text("III — Creatures you control gain deathtouch until end of turn."),
        )
}
