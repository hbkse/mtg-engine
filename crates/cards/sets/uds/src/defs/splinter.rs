use crate::helpers::*;
use crate::ids::SPLINTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Splinter: Exile target artifact. Search its controller's graveyard, hand, and library for all cards with the same name as that artifact and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLINTER, "Splinter", "{2}{G}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            exile_all_with_that_name(),
        ]),
    )
}
