use crate::ids::TECTONIC_RIFT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tectonic Rift: Destroy target land. Creatures without flying can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TECTONIC_RIFT, "Tectonic Rift", "{3}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 611.2c: a rules change, covering every creature without
            // flying this turn, not only those there as it resolved.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().without_keyword(Flying),
                restriction: Restriction::CantBlock,
            })]),
        ]),
    )
}
