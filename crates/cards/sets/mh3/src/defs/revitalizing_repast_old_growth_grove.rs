use crate::helpers::plus_one_counter_on;
use crate::ids::REVITALIZING_REPAST_OLD_GROWTH_GROVE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Revitalizing Repast: Put a +1/+1 counter on target creature. It gains indestructible until end of turn.
// // Old-Growth Grove: This land enters tapped.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        REVITALIZING_REPAST_OLD_GROWTH_GROVE,
        "Revitalizing Repast",
        "{B/G}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter_on(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(REVITALIZING_REPAST_OLD_GROWTH_GROVE, "Old-Growth Grove")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana_of_choice(&[
                ManaType::Black,
                ManaType::Green,
            ])),
    )
}
