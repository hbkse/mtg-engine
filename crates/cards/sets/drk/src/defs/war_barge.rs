use crate::helpers::*;
use crate::ids::WAR_BARGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// War Barge: {3}: Target creature gains islandwalk until end of turn. When this artifact leaves the battlefield this turn, destroy that creature. A creature destroyed this way can't be regenerated. (A creature with islandwalk can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAR_BARGE, "War Barge", "{4}").with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Islandwalk),
                // Rule 603.7b: a delayed trigger this turn about the target.
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::this_leaves())),
                    Effect::destroy_no_regeneration(Objects::Target(0)),
                )
                .this_turn(),
            ]),
        )
        .with_text("{3}: Target creature gains islandwalk until end of turn. When this artifact leaves the battlefield this turn, destroy that creature. A creature destroyed this way can't be regenerated."),
    )
}
