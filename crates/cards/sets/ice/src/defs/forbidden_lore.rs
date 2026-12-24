use crate::ids::FORBIDDEN_LORE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forbidden Lore: Enchant land
// Enchanted land has "{T}: Target creature gets +2/+1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FORBIDDEN_LORE,
        "Forbidden Lore",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(Objects::Target(0), 2, 1),
            )
            .with_text("{T}: Target creature gets +2/+1 until end of turn."),
        ),
    }))
}
