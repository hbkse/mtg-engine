use crate::helpers::*;
use crate::ids::SHIELD_DANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shield Dancer: {2}{W}: The next time target attacking creature would deal combat damage to this creature this turn, that creature deals that damage to itself instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIELD_DANCER, "Shield Dancer", "{2}{W}", &["Human", "Rebel"], 1, 3).with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            // Rules 614.9 / 615.8.
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next_time()
                .combat()
                .from(Objects::Target(0))
                .redirect_to(DamageTo::Target(0))
                .effect(),
        )
        .with_text("{2}{W}: The next time target attacking creature would deal combat damage to this creature this turn, that creature deals that damage to itself instead."),
    )
}
