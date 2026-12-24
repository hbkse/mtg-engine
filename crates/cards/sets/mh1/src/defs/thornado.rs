use crate::ids::THORNADO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thornado: Destroy target creature with flying.
// Cycling {1}{G} ({1}{G}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(THORNADO, "Thornado", "{2}{G}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{1}{G}"))
}
