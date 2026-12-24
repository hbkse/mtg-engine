use crate::ids::HOT_SPRINGS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hot Springs: Enchant land you control
// Enchanted land has "{T}: Prevent the next 1 damage that would be dealt to any target this turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HOT_SPRINGS,
        "Hot Springs",
        "{1}{G}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
            )
            .with_text(
                "{T}: Prevent the next 1 damage that would be dealt to any target this turn.",
            ),
        ),
    }))
}
