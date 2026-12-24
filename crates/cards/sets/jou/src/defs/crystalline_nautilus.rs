use crate::ids::CRYSTALLINE_NAUTILUS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crystalline Nautilus: Bestow {3}{U}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// When this permanent becomes the target of a spell or ability, sacrifice it.
// Enchanted creature gets +4/+4 and has "When this creature becomes the target of a spell or ability, sacrifice it."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYSTALLINE_NAUTILUS,
        "Crystalline Nautilus",
        "{2}{U}",
        &["Nautilus"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .bestow("{3}{U}{U}")
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this permanent becomes the target of a spell or ability, sacrifice it."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text(
                "When this creature becomes the target of a spell or ability, sacrifice it.",
            ),
        ),
    }))
}
