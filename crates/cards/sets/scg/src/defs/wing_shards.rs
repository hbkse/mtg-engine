use crate::helpers::*;
use crate::ids::WING_SHARDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wing Shards: Target player sacrifices an attacking creature of their choice.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WING_SHARDS, "Wing Shards", "{1}{W}{W}")
        .spell(
            vec![TargetSpec::player()],
            sacrifices(
                PlayerRef::Target(0),
                ObjectFilter::creature().attacking(),
                1,
            ),
        )
        .with_ability(Ability::storm())
}
