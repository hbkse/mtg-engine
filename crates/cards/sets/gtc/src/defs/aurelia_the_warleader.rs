use crate::helpers::*;
use crate::ids::AURELIA_THE_WARLEADER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Aurelia, the Warleader: Flying, vigilance, haste. Whenever Aurelia attacks for the first time each turn, untap all creatures you control. After this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURELIA_THE_WARLEADER,
        "Aurelia, the Warleader",
        "{2}{R}{R}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance, Haste])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(creatures_you_control())),
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever Aurelia attacks for the first time each turn, untap all creatures you control. After this phase, there is an additional combat phase."),
    )
}
