use crate::helpers::*;
use crate::ids::LESSER_MASTICORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lesser Masticore: As an additional cost to cast this spell, discard a card.
// {4}: This creature deals 1 damage to target creature.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LESSER_MASTICORE,
        "Lesser Masticore",
        "{2}",
        &["Masticore"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{4}: This creature deals 1 damage to target creature."),
    )
    .with_ability(Ability::persist())
}
