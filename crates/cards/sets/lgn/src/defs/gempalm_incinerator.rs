use crate::helpers::*;
use crate::ids::GEMPALM_INCINERATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gempalm Incinerator: Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)
// When you cycle this card, you may have it deal X damage to target creature, where X is the number of Goblins on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEMPALM_INCINERATOR,
        "Gempalm Incinerator",
        "{2}{R}",
        &["Goblin"],
        2,
        1,
    )
    .with_ability(Ability::cycling("{1}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::creature()],
            may(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: number_of("Goblin"),
            }),
        )
        .with_text("When you cycle this card, you may have it deal X damage to target creature, where X is the number of Goblins on the battlefield."),
    )
}
