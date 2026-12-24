use crate::helpers::*;
use crate::ids::LORE_DRAKKIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lore Drakkis: Mutate {U/R}{U/R} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORE_DRAKKIS,
        "Lore Drakkis",
        "{1}{U}{R}",
        &["Lizard", "Beast"],
        2,
        3,
    )
    .mutate("{U/R}{U/R}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever this creature mutates, return target instant or sorcery card from your graveyard to your hand."),
    )
}
