use crate::helpers::*;
use crate::ids::ENDBRINGER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Endbringer: Untap this creature during each other player's untap step.
// {T}: This creature deals 1 damage to any target.
// {C}, {T}: Target creature can't attack or block this turn.
// {C}{C}, {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENDBRINGER, "Endbringer", "{5}{C}", &["Eldrazi"], 5, 5)
        .with_ability(Ability::Static(
            StaticAbility::UntapDuringOtherPlayersUntapSteps {
                filter: ObjectFilter::attached_self(),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This creature deals 1 damage to any target."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{C}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(
                    Objects::Target(0),
                    mtg_engine_core::ability::Restriction::CantAttackOrBlock,
                ),
            )
            .with_text("{C}, {T}: Target creature can't attack or block this turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{C}{C}"), Cost::Tap], vec![], Effect::draw(1))
                .with_text("{C}{C}, {T}: Draw a card."),
        )
}
