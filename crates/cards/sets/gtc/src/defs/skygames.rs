use crate::ids::SKYGAMES;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skygames: Enchant land. Enchanted land has "{T}: Target creature gains flying until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SKYGAMES,
        "Skygames",
        "{1}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        // Rule 113.10a: the activation instruction is part of the
        // ability the land gains.
        ability: Box::new(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text(
                "{T}: Target creature gains flying until end of turn. Activate only as a sorcery.",
            ),
        ),
    }))
}
