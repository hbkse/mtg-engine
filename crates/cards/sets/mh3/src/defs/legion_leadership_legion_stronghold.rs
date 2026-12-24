use crate::ids::LEGION_LEADERSHIP_LEGION_STRONGHOLD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Legion Leadership: Until end of turn, double target creature's power and it gains first strike.
// // Legion Stronghold: This land enters tapped.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        LEGION_LEADERSHIP_LEGION_STRONGHOLD,
        "Legion Leadership",
        "{1}{R/W}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 701.10b: +X/+0, X its power as this resolves.
            Effect::double_power(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(LEGION_LEADERSHIP_LEGION_STRONGHOLD, "Legion Stronghold")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana_of_choice(&[
                ManaType::Red,
                ManaType::White,
            ])),
    )
}
