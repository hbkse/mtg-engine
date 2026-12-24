use crate::ids::THRABEN_EXORCISM;
use mtg_engine_core::ability::KeywordAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thraben Exorcism: Exile target Spirit, creature with disturb, or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THRABEN_EXORCISM, "Thraben Exorcism", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().subtype("Spirit"),
            ObjectFilter::creature().with_keyword_ability(KeywordAbility::Disturb, true),
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        ]))],
        Effect::exile(Objects::Target(0)),
    )
}
