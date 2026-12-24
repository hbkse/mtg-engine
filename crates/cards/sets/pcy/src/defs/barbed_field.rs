use crate::ids::BARBED_FIELD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barbed Field: Enchant land
// Enchanted land has "{T}: This land deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BARBED_FIELD,
        "Barbed Field",
        "{2}{R}{R}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This land deals 1 damage to any target."),
        ),
    }))
}
