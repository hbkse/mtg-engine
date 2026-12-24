use crate::ids::HARMS_WAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Harm's Way: The next 2 damage that a source of your choice would deal to you and/or permanents you control this turn is dealt to any target instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARMS_WAY, "Harm's Way", "{W}").spell(
        vec![TargetSpec::any_target()],
        // Rule 614.9: one redirection shield for you and your permanents.
        DamageShield::to(DamageTo::Several(vec![
            DamageTo::Players(PlayerRef::Controller),
            DamageTo::Each(ObjectFilter::permanent().you_control()),
        ]))
        .next(Amount::Fixed(2))
        .redirect_to(DamageTo::Target(0))
        .from_chosen_source(ObjectFilter::permanent()),
    )
}
