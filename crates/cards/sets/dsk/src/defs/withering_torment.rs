use crate::helpers::lose;
use crate::ids::WITHERING_TORMENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Withering Torment: Destroy target creature or enchantment. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITHERING_TORMENT, "Withering Torment", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_type(CardType::Enchantment),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            lose(2, PlayerRef::Controller),
        ]),
    )
}
