use crate::helpers::*;
use crate::ids::SCOUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Scour: Exile target enchantment. Search its controller's graveyard, hand, and library for all cards with the same name as that enchantment and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCOUR, "Scour", "{2}{W}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            exile_all_with_that_name(),
        ]),
    )
}
