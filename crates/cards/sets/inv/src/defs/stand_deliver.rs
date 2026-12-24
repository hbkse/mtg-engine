use crate::ids::STAND_DELIVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stand // Deliver
// Stand ({W}, Instant): Prevent the next 2 damage that would be dealt to target creature this turn.
// Deliver ({2}{U}, Instant): Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    let id = STAND_DELIVER;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Stand", "{W}").spell(
            vec![TargetSpec::creature()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        ),
        CardDefinition::instant(id, "Deliver", "{2}{U}").spell(
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
