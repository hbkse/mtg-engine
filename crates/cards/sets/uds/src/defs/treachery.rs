use crate::ids::TREACHERY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Treachery: Enchant creature
// When this Aura enters, untap up to five lands.
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TREACHERY,
        "Treachery",
        "{3}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                max: 5,
            },
        )
        .with_text("When this Aura enters, untap up to five lands."),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
