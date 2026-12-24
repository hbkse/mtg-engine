use crate::helpers::*;
use crate::ids::QUASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Quash: Counter target instant or sorcery spell. Search its controller's graveyard, hand, and library for all cards with the same name as that spell and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUASH, "Quash", "{2}{U}{U}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        Effect::seq(vec![Effect::counter(0), exile_all_with_that_name()]),
    )
}
