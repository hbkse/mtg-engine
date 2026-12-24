use crate::helpers::*;
use crate::ids::SANDALS_OF_ABDALLAH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Sandals of Abdallah: {2}, {T}: Target creature gains islandwalk until end of turn. When that creature dies this turn, destroy this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SANDALS_OF_ABDALLAH, "Sandals of Abdallah", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Islandwalk),
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Target(0),
                        to_graveyard: true,
                        to_exile: false,
                        elsewhere: false,
                    },
                    Effect::Destroy(Objects::This),
                )
                .this_turn(),
            ]),
        )
        .with_text("{2}, {T}: Target creature gains islandwalk until end of turn. When that creature dies this turn, destroy this artifact."),
    )
}
