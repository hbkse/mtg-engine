use crate::ids::VERDANT_FIELD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Verdant Field: Enchant land
// Enchanted land has "{T}: Target creature gets +1/+1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VERDANT_FIELD,
        "Verdant Field",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 1),
            )
            .with_text("{T}: Target creature gets +1/+1 until end of turn."),
        ),
    }))
}
