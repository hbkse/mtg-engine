use crate::ids::NEED_FOR_SPEED;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Need for Speed: Sacrifice a land: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NEED_FOR_SPEED, "Need for Speed", "{R}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("Sacrifice a land: Target creature gains haste until end of turn."),
    )
}
