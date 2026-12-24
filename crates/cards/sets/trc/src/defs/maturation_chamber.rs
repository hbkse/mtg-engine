use crate::helpers::*;
use crate::ids::MATURATION_CHAMBER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Maturation Chamber: Whenever you cast an artifact spell, put a charge counter on this artifact.
// {4}, {T}: Create a 1/1 colorless Borg artifact creature token for each charge counter on this artifact. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MATURATION_CHAMBER, "Maturation Chamber", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever you cast an artifact spell, put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("trc", token_ids::BORG),
                    charge_counters(),
                ),
            )
            .activate_only_as_sorcery()
            .with_text("{4}, {T}: Create a 1/1 colorless Borg artifact creature token for each charge counter on this artifact. Activate only as a sorcery."),
        )
}
