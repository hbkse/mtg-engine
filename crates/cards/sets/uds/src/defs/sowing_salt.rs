use crate::helpers::*;
use crate::ids::SOWING_SALT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Sowing Salt: Exile target nonbasic land. Search its controller's graveyard, hand, and library for all cards with the same name as that land and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOWING_SALT, "Sowing Salt", "{2}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            exile_all_with_that_name(),
        ]),
    )
}
