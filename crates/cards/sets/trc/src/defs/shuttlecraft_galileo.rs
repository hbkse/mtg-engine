use crate::helpers::*;
use crate::ids::SHUTTLECRAFT_GALILEO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shuttlecraft Galileo: Landfall — Whenever a land you control enters, create a 1/1 red Officer creature token.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Flying
// Whenever Shuttlecraft Galileo attacks, up to seven target attacking creatures gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHUTTLECRAFT_GALILEO, "Shuttlecraft Galileo", "{3}{W}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(3, 3)
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::create_tokens(token("trc", token_ids::OFFICER), 1),
            )
            .with_text("Landfall — Whenever a land you control enters, create a 1/1 red Officer creature token."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            6,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![TargetSpec::object(ObjectFilter::creature().attacking())
                        .up_to(Amount::Fixed(7))],
                    Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
                )
                .with_text("Whenever Shuttlecraft Galileo attacks, up to seven target attacking creatures gain flying until end of turn."),
            ],
            true,
        )
}
