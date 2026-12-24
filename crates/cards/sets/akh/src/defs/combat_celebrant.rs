use crate::helpers::*;
use crate::ids::COMBAT_CELEBRANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
// If this creature hasn't been exerted this turn, you may exert it as it attacks. When you do, untap all other creatures you control and after this phase, there is an additional combat phase. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMBAT_CELEBRANT,
        "Combat Celebrant",
        "{2}{R}",
        &["Human", "Warrior"],
        4,
        1,
    )
    .with_ability(Ability::exert_as_it_attacks_if_not_exerted_this_turn())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(creatures_you_control().other())),
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("When you do, untap all other creatures you control and after this phase, there is an additional combat phase."),
    )
}
