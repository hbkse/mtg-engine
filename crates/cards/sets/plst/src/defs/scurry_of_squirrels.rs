use crate::helpers::*;
use crate::ids::SCURRY_OF_SQUIRRELS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Scurry of Squirrels: Myriad, myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token that's a copy of this creature that's tapped and attacking that player or a planeswalker they control. Then do it again. Exile the tokens at end of combat.)
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCURRY_OF_SQUIRRELS,
        "Scurry of Squirrels",
        "{2}{G}",
        &["Squirrel", "Scout"],
        2,
        2,
    )
    // Rule 702.116b: each instance triggers separately.
    .with_ability(Ability::myriad())
    .with_ability(Ability::myriad())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, put a +1/+1 counter on target creature you control."),
    )
}
