use crate::helpers::*;
use crate::ids::GENERALS_REGALIA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// General's Regalia: {3}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to target creature you control instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GENERALS_REGALIA, "General's Regalia", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::creature().you_control()],
            // Rules 609.7a / 614.9.
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next_time()
                .redirect_to(DamageTo::Target(0))
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
        .with_text("{3}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to target creature you control instead."),
    )
}
