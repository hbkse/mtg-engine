use crate::ids::DRUIDS_DELIVERANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, PlayerRef};

// Druid's Deliverance: Prevent all combat damage that would be dealt to you this turn. Populate. (To populate, create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRUIDS_DELIVERANCE, "Druid's Deliverance", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn, to you only.
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .combat()
                .effect(),
            Effect::populate(),
        ]),
    )
}
