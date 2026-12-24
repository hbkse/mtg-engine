use crate::ids::LIGHTNING_CRAFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lightning Crafter: Champion a Goblin or Shaman (When this enters, sacrifice it unless you exile another Goblin or Shaman you control. When this leaves the battlefield, that card returns to the battlefield.)
// {T}: This creature deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_CRAFTER,
        "Lightning Crafter",
        "{3}{R}",
        &["Goblin", "Shaman"],
        3,
        3,
    )
    .champion(
        ObjectFilter::permanent()
            .subtype("Goblin")
            .subtype("Shaman"),
        "a Goblin or Shaman",
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("{T}: This creature deals 3 damage to any target."),
    )
}
