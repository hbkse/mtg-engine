use crate::ids::FLOWERING_FIELD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flowering Field: Enchant land
// Enchanted land has "{T}: Prevent the next 1 damage that would be dealt to any target this turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FLOWERING_FIELD,
        "Flowering Field",
        "{1}{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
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
